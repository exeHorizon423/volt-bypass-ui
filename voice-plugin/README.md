# VoltVoice (server plugin)

Voice chat for players using the VOLT launcher. Runs on Paper (Minecraft 26.3).
Protocol: [docs/voice-protocol.md](../docs/voice-protocol.md).

## Install

1. Download `VoltVoice-plugin` from the latest "voice-plugin" workflow run (Actions tab) and unzip it.
2. Put `VoltVoice-1.0.0.jar` in your server's `plugins/` folder.
3. Start the server once. It creates `plugins/VoltVoice/config.yml`.
4. **Open the UDP port 24454** in your host's panel / firewall (UDP, not TCP). This is the one thing people forget.
5. Restart. The console shows a line like
   `Voice listening on UDP 0.0.0.0:24454 (players connect to your server address:24454)`.

Players need no mod or plugin on their side beyond the VOLT launcher.

## Config walkthrough (`plugins/VoltVoice/config.yml`)

| Key | Meaning |
|---|---|
| `server.host` | Public IP or domain for voice. Leave empty to use the address players joined with. |
| `udp.port` | The PUBLIC UDP port players connect to. Open this one. Default 24454. |
| `udp.bind-address` | Leave `0.0.0.0` unless you know better. |
| `udp.local-port` | Only if your host maps a public port X to another port Y: put Y here. `0` = same as `udp.port`. |
| `voice.range` | How far (blocks) players hear each other. |
| `voice.group-also-proximity` | `true`: group members also hear nearby players. |
| `voice.max-packet-rate` | Voice packets per player per second before extras are ignored. |
| `groups.*` | Turn groups on/off and set limits. |
| `messages.*` | The pop-up texts players see. Translate freely. |

## Commands

* `/voltvoice status` shows sessions and groups (permission `voltvoice.admin`, default: ops).
* `/voltvoice reload` re-reads the config. A change of UDP port needs a restart.

## Troubleshooting

* "UDP port 24454 is already in use": another program uses it. Change `udp.port`.
* Players join but nobody hears anything: the UDP port is not open (it must be UDP).
* The plugin only works if the client registers the `volt:voice` plugin channel (the VOLT launcher does).

## Build

```
cd voice-plugin
gradle build        # needs JDK 25; jar in build/libs/
```
CI: `.github/workflows/voice-plugin.yml` (artifact `VoltVoice-plugin`).
