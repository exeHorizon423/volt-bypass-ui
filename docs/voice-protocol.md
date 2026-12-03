# Volt Voice protocol, version 1

Voice chat between the VOLT client and a Paper plugin (`voice-plugin/`).
Control messages travel on the Minecraft plugin channel `volt:voice`; audio
travels over UDP. All integers are big-endian. A *string* is a `u16` byte
length followed by UTF-8 (at most 64 bytes). A *uuid* is 16 raw bytes.

## Control channel `volt:voice` (play phase)

First byte is the message type.

Server to client:

| type | name | body |
|---|---|---|
| 0x01 | HELLO | `u8 version(=1)`, `u16 udpPort`, `u32 sessionId`, `32 bytes key`, `u8 codec(=1)`, `u16 range` (blocks), `u8 flags` (bit0 groups enabled), `string host` (empty: use the address the client joined with) |
| 0x02 | GROUP_STATE | `u8 inGroup`; if 1: `string name`, `u8 hasPassword`, `u8 n`, then n times (`uuid`, `string name`) |
| 0x03 | GROUP_LIST | `u16 n`, then n times (`string name`, `u8 hasPassword`, `u8 members`) |
| 0x04 | MESSAGE | `string text` (error or info toast, e.g. "Wrong password") |
| 0x05 | PLAYER_FLAGS | `u16 n`, then n times (`uuid`, `u8 flags`). flags: bit0 muted, bit1 voice off. Sent to everyone on join and on every change, so clients can draw other players' mic icons. A player with no voice client has no entry (clients treat that as "not connected"). |

Client to server:

| type | name | body |
|---|---|---|
| 0x10 | GROUP_CREATE | `string name`, `string password` (empty: none) |
| 0x11 | GROUP_JOIN | `string name`, `string password` |
| 0x12 | GROUP_LEAVE | none |
| 0x13 | GROUP_LIST_REQ | none |
| 0x14 | SET_FLAGS | `u8 flags` (same bits as PLAYER_FLAGS) |

The plugin answers a create/join with GROUP_STATE (or MESSAGE on failure) and
sends GROUP_STATE to the other members when membership changes. A group is
deleted when its last member leaves or disconnects. Names are unique,
case-insensitive.

## UDP

Packet: `u8 version(=1)`, `u8 type`, `u32 sessionId`, `12 bytes nonce`,
then ChaCha20-Poly1305 ciphertext followed by the 16-byte tag. The key is the one in
HELLO. The AAD is the first 6 bytes (version, type, sessionId). The first nonce
byte is `0x00` for client to server and `0x01` for server to client; the other
11 bytes are a per-direction counter. Packets that fail to decrypt are dropped
silently. The server remembers each session's latest source address.

| type | direction | body (plaintext) |
|---|---|---|
| 0x01 PING | C to S | `u64 timestamp`. The client sends it every second until it gets a PONG, then every 5 seconds as a keep-alive. |
| 0x02 PONG | S to C | the same 8 bytes |
| 0x10 AUDIO | C to S | `u8 codec`, `u32 seq`, frame bytes |
| 0x11 AUDIO | S to C | `uuid sender`, `u8 codec`, `u32 seq`, `u8 gain` (0..255 is 0.0..1.0, computed by the server from distance), `u8 mode` (0 nearby, 1 group), frame bytes |

The server never decodes audio. For a 0x10 packet from player P it picks the
recipients and re-encrypts a 0x11 packet for each with its own session key:

* P in a group: every other member of that group (mode 1, gain 255), plus
  nearby players per the next rule only if `group.also-proximity` is true.
* Otherwise: every other player in the same world within `range` blocks
  (mode 0). `gain = 255 * (1 - dist/range)^1.5`, at least 8 for anyone in range.
* Never to players whose own flags say "voice off". Drop audio from players
  whose flags say muted.
* Drop packets larger than 1200 bytes, and more than 100 packets per second
  per player.

Codec 1: IMA ADPCM, 16 kHz mono, 20 ms frames of 320 samples. Frame bytes are
`i16 predictor`, `u8 stepIndex`, then 160 bytes (two 4-bit codes per byte, low
nibble first). Frames decode independently.

## Implementation notes

Decisions made by the `voice-plugin/` implementation where the text above is silent:

* **Channel registration.** Paper only delivers `sendPluginMessage` to players whose client has registered the channel (`minecraft:register` containing `volt:voice`). The client must send that registration. The plugin sends HELLO 20 ticks after join and sends it again if the client registers the channel later and has not completed the UDP handshake.
* **Nonce counter.** Server to client nonce: `01 00 00 00` followed by an 8 byte big-endian counter starting at 0. The server does not check the client's counter (no replay window).
* **Gain.** `floor(255 * (1 - dist/range)^1.5)`, then clamped to 8..255. "In range" is `dist <= range` (3D distance, same world).
* **Strings.** Written strings longer than 64 bytes are cut at a character boundary; received strings over 64 bytes or invalid UTF-8 drop the whole message.
* **Group names.** Trimmed; must be non-empty, without control characters, at most `groups.max-name-length` (max 32) characters and 64 UTF-8 bytes. Passwords at most 32 characters. Group size is capped at 255 (the `n` field is a u8).
* **Create/join while in a group** first leaves the old group (its members get a GROUP_STATE). Joining the group you are in just resends GROUP_STATE. A group list request while groups are disabled returns an empty list.
* **PLAYER_FLAGS.** A player is listed after their first valid PING or SET_FLAGS. On that first contact the player gets the full list and everyone else gets a one entry delta. Later changes send a delta to everyone online (including the player) only when the flags actually changed. There is no removal message when a player leaves; clients should drop entries of players that leave the world.
* **Rate limit.** Counts authenticated UDP packets (pings included) per session in fixed one second windows. Datagrams over 1200 bytes are dropped before decryption.
* **Muted / voice off.** A muted sender is dropped; a "voice off" player may still send but never receives.
* **Group audio** goes to group members in any world at gain 255 (mode 1), only to members who have completed the handshake and are not voice off.
* **MESSAGE texts** come from `messages.*` in config and are cut to 64 bytes.
