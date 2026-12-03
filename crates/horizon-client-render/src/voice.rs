//! Voice chat client: the wire protocol of `docs/voice-protocol.md` (control
//! messages, encrypted UDP packets), the ADPCM codec, a small jitter buffer
//! and, with the `audio` feature, microphone capture and speaker playback.
//!
//! Everything but the audio devices is plain code with unit tests.

use std::collections::{HashMap, VecDeque};
use std::net::{ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};

/// The plugin channel carrying control messages.
pub const CHANNEL: &str = "volt:voice";
/// Vanilla's channel registration message; the server only delivers
/// `volt:voice` to clients that listed it here.
pub const REGISTER_CHANNEL: &str = "minecraft:register";
pub const PROTOCOL_VERSION: u8 = 1;
pub const SAMPLE_RATE: u32 = 16_000;
pub const FRAME_SAMPLES: usize = 320;
const FLAG_MUTED: u8 = 1;
const FLAG_OFF: u8 = 2;

/// The payload of the `minecraft:register` message announcing our channel.
pub fn register_payload() -> Vec<u8> {
    let mut v = CHANNEL.as_bytes().to_vec();
    v.push(0);
    v
}

// ───────────────────────────── ADPCM ─────────────────────────────

const STEPS: [i32; 89] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
    73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408, 449,
    494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272,
    2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493,
    10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767,
];
const INDEX_ADJUST: [i32; 16] = [-1, -1, -1, -1, 2, 4, 6, 8, -1, -1, -1, -1, 2, 4, 6, 8];

/// Encoder state carried from frame to frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct AdpcmEncoder {
    pred: i32,
    index: i32,
}

impl AdpcmEncoder {
    /// Encodes `FRAME_SAMPLES` samples: `i16 predictor`, `u8 index`, 160 bytes.
    pub fn encode(&mut self, pcm: &[i16]) -> Vec<u8> {
        let mut out = Vec::with_capacity(3 + FRAME_SAMPLES / 2);
        out.extend_from_slice(&(self.pred as i16).to_be_bytes());
        out.push(self.index as u8);
        let mut pending: Option<u8> = None;
        for &sample in pcm.iter().take(FRAME_SAMPLES) {
            let code = self.encode_one(i32::from(sample));
            match pending.take() {
                None => pending = Some(code),
                Some(low) => out.push(low | (code << 4)),
            }
        }
        if let Some(low) = pending {
            out.push(low);
        }
        out
    }
    fn encode_one(&mut self, sample: i32) -> u8 {
        let mut diff = sample - self.pred;
        let mut code = 0u8;
        if diff < 0 {
            code = 8;
            diff = -diff;
        }
        let mut step = STEPS[self.index as usize];
        let mut diffq = step >> 3;
        if diff >= step {
            code |= 4;
            diff -= step;
            diffq += step;
        }
        step >>= 1;
        if diff >= step {
            code |= 2;
            diff -= step;
            diffq += step;
        }
        step >>= 1;
        if diff >= step {
            code |= 1;
            diffq += step;
        }
        self.pred = (self.pred + if code & 8 != 0 { -diffq } else { diffq }).clamp(-32768, 32767);
        self.index = (self.index + INDEX_ADJUST[code as usize]).clamp(0, 88);
        code
    }
}

/// Decodes one frame; `None` when it is too short.
pub fn adpcm_decode(frame: &[u8]) -> Option<Vec<i16>> {
    if frame.len() < 3 {
        return None;
    }
    let mut pred = i32::from(i16::from_be_bytes([frame[0], frame[1]]));
    let mut index = i32::from(frame[2]).clamp(0, 88);
    let mut out = Vec::with_capacity(FRAME_SAMPLES);
    'bytes: for &byte in &frame[3..] {
        for code in [byte & 15, byte >> 4] {
            let step = STEPS[index as usize];
            let mut diffq = step >> 3;
            if code & 4 != 0 {
                diffq += step;
            }
            if code & 2 != 0 {
                diffq += step >> 1;
            }
            if code & 1 != 0 {
                diffq += step >> 2;
            }
            pred = (pred + if code & 8 != 0 { -diffq } else { diffq }).clamp(-32768, 32767);
            index = (index + INDEX_ADJUST[code as usize]).clamp(0, 88);
            out.push(pred as i16);
            if out.len() >= FRAME_SAMPLES {
                break 'bytes;
            }
        }
    }
    Some(out)
}

// ─────────────────────────── control messages ───────────────────────────

#[derive(Clone, Debug, PartialEq)]
pub struct Hello {
    pub version: u8,
    pub udp_port: u16,
    pub session: u32,
    pub key: [u8; 32],
    pub codec: u8,
    pub range: u16,
    pub flags: u8,
    pub host: String,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct GroupInfo {
    pub name: String,
    pub has_password: bool,
    pub members: Vec<(u128, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GroupEntry {
    pub name: String,
    pub has_password: bool,
    pub members: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ServerMsg {
    Hello(Hello),
    GroupState(Option<GroupInfo>),
    GroupList(Vec<GroupEntry>),
    Message(String),
    PlayerFlags(Vec<(u128, u8)>),
}

struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.i.checked_add(n)?;
        let s = self.b.get(self.i..end)?;
        self.i = end;
        Some(s)
    }
    fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|s| s[0])
    }
    fn u16(&mut self) -> Option<u16> {
        self.take(2).map(|s| u16::from_be_bytes([s[0], s[1]]))
    }
    fn u32(&mut self) -> Option<u32> {
        self.take(4)
            .map(|s| u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn uuid(&mut self) -> Option<u128> {
        self.take(16).map(|s| {
            let mut a = [0u8; 16];
            a.copy_from_slice(s);
            u128::from_be_bytes(a)
        })
    }
    fn string(&mut self) -> Option<String> {
        let n = usize::from(self.u16()?);
        if n > 64 {
            return None;
        }
        String::from_utf8(self.take(n)?.to_vec()).ok()
    }
}

/// Parses a `volt:voice` payload from the server.
pub fn parse_server(data: &[u8]) -> Option<ServerMsg> {
    let mut r = Reader { b: data, i: 0 };
    match r.u8()? {
        0x01 => {
            let version = r.u8()?;
            let udp_port = r.u16()?;
            let session = r.u32()?;
            let mut key = [0u8; 32];
            key.copy_from_slice(r.take(32)?);
            let codec = r.u8()?;
            let range = r.u16()?;
            let flags = r.u8()?;
            let host = r.string()?;
            Some(ServerMsg::Hello(Hello {
                version,
                udp_port,
                session,
                key,
                codec,
                range,
                flags,
                host,
            }))
        }
        0x02 => {
            if r.u8()? == 0 {
                return Some(ServerMsg::GroupState(None));
            }
            let name = r.string()?;
            let has_password = r.u8()? != 0;
            let n = r.u8()?;
            let mut members = Vec::new();
            for _ in 0..n {
                members.push((r.uuid()?, r.string()?));
            }
            Some(ServerMsg::GroupState(Some(GroupInfo {
                name,
                has_password,
                members,
            })))
        }
        0x03 => {
            let n = r.u16()?;
            let mut list = Vec::new();
            for _ in 0..n.min(512) {
                list.push(GroupEntry {
                    name: r.string()?,
                    has_password: r.u8()? != 0,
                    members: r.u8()?,
                });
            }
            Some(ServerMsg::GroupList(list))
        }
        0x04 => Some(ServerMsg::Message(r.string()?)),
        0x05 => {
            let n = r.u16()?;
            let mut list = Vec::new();
            for _ in 0..n.min(4096) {
                list.push((r.uuid()?, r.u8()?));
            }
            Some(ServerMsg::PlayerFlags(list))
        }
        _ => None,
    }
}

fn put_string(out: &mut Vec<u8>, s: &str) {
    let mut end = s.len().min(64);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    out.extend_from_slice(&(end as u16).to_be_bytes());
    out.extend_from_slice(&s.as_bytes()[..end]);
}

pub fn msg_group_create(name: &str, password: &str) -> Vec<u8> {
    let mut v = vec![0x10];
    put_string(&mut v, name);
    put_string(&mut v, password);
    v
}
pub fn msg_group_join(name: &str, password: &str) -> Vec<u8> {
    let mut v = vec![0x11];
    put_string(&mut v, name);
    put_string(&mut v, password);
    v
}
pub fn msg_group_leave() -> Vec<u8> {
    vec![0x12]
}
pub fn msg_group_list() -> Vec<u8> {
    vec![0x13]
}
pub fn msg_set_flags(flags: u8) -> Vec<u8> {
    vec![0x14, flags]
}

// ───────────────────────────── UDP packets ─────────────────────────────

pub const UDP_PING: u8 = 0x01;
pub const UDP_PONG: u8 = 0x02;
pub const UDP_AUDIO_UP: u8 = 0x10;
pub const UDP_AUDIO_DOWN: u8 = 0x11;

fn nonce_for(direction: u8, counter: u64) -> [u8; 12] {
    let mut n = [0u8; 12];
    n[0] = direction;
    n[4..].copy_from_slice(&counter.to_be_bytes());
    n
}

/// Builds an encrypted packet. `direction` is 0 for client to server.
pub fn seal(
    key: &[u8; 32],
    direction: u8,
    ptype: u8,
    session: u32,
    counter: u64,
    body: &[u8],
) -> Vec<u8> {
    let mut head = vec![PROTOCOL_VERSION, ptype];
    head.extend_from_slice(&session.to_be_bytes());
    let nonce = nonce_for(direction, counter);
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let sealed = cipher
        .encrypt(
            Nonce::from_slice(&nonce),
            Payload {
                msg: body,
                aad: &head,
            },
        )
        .unwrap_or_default();
    let mut out = head;
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&sealed);
    out
}

/// Decrypts a packet that must come from `direction`.
pub fn open(key: &[u8; 32], direction: u8, packet: &[u8]) -> Option<(u8, u32, Vec<u8>)> {
    if packet.len() < 6 + 12 + 16 || packet[0] != PROTOCOL_VERSION {
        return None;
    }
    let nonce = &packet[6..18];
    if nonce[0] != direction {
        return None;
    }
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let plain = cipher
        .decrypt(
            Nonce::from_slice(nonce),
            Payload {
                msg: &packet[18..],
                aad: &packet[..6],
            },
        )
        .ok()?;
    Some((
        packet[1],
        u32::from_be_bytes([packet[2], packet[3], packet[4], packet[5]]),
        plain,
    ))
}

pub fn audio_up_body(seq: u32, frame: &[u8]) -> Vec<u8> {
    let mut b = vec![1];
    b.extend_from_slice(&seq.to_be_bytes());
    b.extend_from_slice(frame);
    b
}

/// A relayed audio packet's parts: sender, gain 0..255, mode, frame.
pub fn parse_audio_down(body: &[u8]) -> Option<(u128, u8, u8, &[u8])> {
    let mut r = Reader { b: body, i: 0 };
    let sender = r.uuid()?;
    let codec = r.u8()?;
    let _seq = r.u32()?;
    let gain = r.u8()?;
    let mode = r.u8()?;
    if codec != 1 {
        return None;
    }
    Some((sender, gain, mode, &body[r.i..]))
}

// ───────────────────────────── playback state ─────────────────────────────

const PREBUFFER: usize = FRAME_SAMPLES * 3;
const MAX_QUEUE: usize = FRAME_SAMPLES * 12;

struct Voice {
    queue: VecDeque<i16>,
    gain: f32,
    started: bool,
    last: Instant,
}

#[derive(Default)]
pub struct Playback {
    voices: HashMap<u128, Voice>,
}

impl Playback {
    pub fn push(&mut self, sender: u128, gain: u8, pcm: &[i16]) {
        let v = self.voices.entry(sender).or_insert_with(|| Voice {
            queue: VecDeque::new(),
            gain: 1.0,
            started: false,
            last: Instant::now(),
        });
        v.gain = f32::from(gain) / 255.0;
        v.last = Instant::now();
        if v.queue.len() + pcm.len() > MAX_QUEUE {
            // Far behind: drop the oldest audio so speech stays current.
            let excess = v.queue.len() + pcm.len() - MAX_QUEUE;
            v.queue.drain(..excess.min(v.queue.len()));
        }
        v.queue.extend(pcm.iter().copied());
    }
    pub fn talking(&self, sender: u128) -> bool {
        self.voices
            .get(&sender)
            .is_some_and(|v| v.last.elapsed() < Duration::from_millis(400))
    }
    /// Mixes `n` samples at 16 kHz into `out` (replaced).
    pub fn mix(&mut self, n: usize, volume: f32, out: &mut Vec<f32>) {
        out.clear();
        out.resize(n, 0.0);
        self.voices
            .retain(|_, v| v.last.elapsed() < Duration::from_secs(5));
        for v in self.voices.values_mut() {
            if !v.started {
                if v.queue.len() < PREBUFFER {
                    continue;
                }
                v.started = true;
            }
            let g = v.gain * volume / 32768.0;
            for slot in out.iter_mut() {
                match v.queue.pop_front() {
                    Some(s) => *slot += f32::from(s) * g,
                    None => {
                        v.started = false;
                        break;
                    }
                }
            }
        }
        for s in out.iter_mut() {
            *s = s.clamp(-1.0, 1.0);
        }
    }
}

// ───────────────────────────── resampling ─────────────────────────────

/// Linear resampler pulling from a 16 kHz source into a device rate.
pub struct Upsampler {
    phase: f32,
    prev: f32,
    cur: f32,
}

impl Default for Upsampler {
    fn default() -> Self {
        Self {
            phase: 0.0,
            prev: 0.0,
            cur: 0.0,
        }
    }
}

impl Upsampler {
    /// How many 16 kHz samples `n_out` device samples at `rate` need.
    pub fn needed(&self, n_out: usize, rate: u32) -> usize {
        let step = SAMPLE_RATE as f32 / rate.max(1) as f32;
        ((self.phase + step * n_out as f32).floor() as usize) + 1
    }
    pub fn run(&mut self, src: &[f32], rate: u32, out: &mut [f32]) {
        let step = SAMPLE_RATE as f32 / rate.max(1) as f32;
        let mut si = 0usize;
        for o in out.iter_mut() {
            while self.phase >= 1.0 {
                self.phase -= 1.0;
                self.prev = self.cur;
                self.cur = src.get(si).copied().unwrap_or(0.0);
                si += 1;
            }
            *o = self.prev + (self.cur - self.prev) * self.phase;
            self.phase += step;
        }
    }
}

/// Averaging decimator from a device rate down to 16 kHz.
#[derive(Default)]
pub struct Downsampler {
    acc: f32,
    count: f32,
    phase: f32,
}

impl Downsampler {
    pub fn run(&mut self, src: &[f32], rate: u32, out: &mut Vec<i16>) {
        let ratio = rate.max(1) as f32 / SAMPLE_RATE as f32;
        for &s in src {
            self.acc += s;
            self.count += 1.0;
            self.phase += 1.0;
            if self.phase >= ratio {
                self.phase -= ratio;
                let v = self.acc / self.count.max(1.0);
                out.push((v.clamp(-1.0, 1.0) * 32767.0) as i16);
                self.acc = 0.0;
                self.count = 0.0;
            }
        }
    }
}

// ───────────────────────────── the client ─────────────────────────────

#[derive(Default)]
struct Shared {
    mic_on: AtomicBool,
    sound_on: AtomicBool,
    mic_percent: AtomicU32,
    speaker_percent: AtomicU32,
    connected: AtomicBool,
    stop: AtomicBool,
    self_talking: AtomicBool,
    playback: Mutex<Playback>,
    error: Mutex<String>,
}

struct Conn {
    shared: Arc<Shared>,
}

impl Drop for Conn {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
    }
}

/// What the options UI shows (copied out every frame).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoiceView {
    pub status: String,
    pub group: Option<GroupInfo>,
    pub groups: Vec<GroupEntry>,
    pub toast: String,
    pub groups_enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VoiceCmd {
    Create { name: String, password: String },
    Join { name: String, password: String },
    Leave,
    Refresh,
}

pub struct VoiceSettingsView {
    pub enabled: bool,
    pub mic: bool,
    pub sound: bool,
    pub mic_volume: u16,
    pub speaker_volume: u16,
}

pub struct VoiceClient {
    conn: Option<Conn>,
    outgoing: Vec<Vec<u8>>,
    pub view: VoiceView,
    pub flags: HashMap<u128, u8>,
    pub range: u16,
    last_flags: Option<u8>,
    listed: bool,
    toast_at: Option<Instant>,
    announced: bool,
}

impl Default for VoiceClient {
    fn default() -> Self {
        Self::new()
    }
}

impl VoiceClient {
    pub fn new() -> Self {
        Self {
            conn: None,
            outgoing: Vec::new(),
            view: VoiceView {
                status: "Not connected".into(),
                ..VoiceView::default()
            },
            flags: HashMap::new(),
            range: 48,
            last_flags: None,
            listed: false,
            toast_at: None,
            announced: false,
        }
    }

    /// Whether `minecraft:register` still has to be sent.
    pub fn needs_register(&mut self) -> bool {
        if self.announced {
            return false;
        }
        self.announced = true;
        true
    }

    pub fn connected(&self) -> bool {
        self.conn
            .as_ref()
            .is_some_and(|c| c.shared.connected.load(Ordering::Relaxed))
    }

    pub fn self_talking(&self) -> bool {
        self.conn
            .as_ref()
            .is_some_and(|c| c.shared.self_talking.load(Ordering::Relaxed))
    }

    pub fn is_talking(&self, uuid: u128) -> bool {
        self.conn.as_ref().is_some_and(|c| {
            c.shared
                .playback
                .lock()
                .map(|p| p.talking(uuid))
                .unwrap_or(false)
        })
    }

    /// Flags of another player: `None` when they have no voice client.
    pub fn flags_of(&self, uuid: u128) -> Option<u8> {
        self.flags.get(&uuid).copied()
    }
    pub fn is_muted(flags: u8) -> bool {
        flags & (FLAG_MUTED | FLAG_OFF) != 0
    }

    pub fn take_outgoing(&mut self) -> Vec<Vec<u8>> {
        std::mem::take(&mut self.outgoing)
    }

    pub fn command(&mut self, cmd: &VoiceCmd) {
        self.outgoing.push(match cmd {
            VoiceCmd::Create { name, password } => msg_group_create(name, password),
            VoiceCmd::Join { name, password } => msg_group_join(name, password),
            VoiceCmd::Leave => msg_group_leave(),
            VoiceCmd::Refresh => msg_group_list(),
        });
    }

    /// Forgets the connection (left the server or the world).
    pub fn disconnect(&mut self) {
        self.conn = None;
        self.flags.clear();
        self.view = VoiceView {
            status: "Not connected".into(),
            ..VoiceView::default()
        };
        self.outgoing.clear();
        self.last_flags = None;
        self.listed = false;
        self.announced = false;
    }

    /// Handles a `volt:voice` payload. `server_host` is the address the
    /// player joined with, used when the plugin names no host.
    pub fn on_control(&mut self, data: &[u8], server_host: &str) {
        let Some(msg) = parse_server(data) else {
            return;
        };
        match msg {
            ServerMsg::Hello(h) => self.connect(&h, server_host),
            ServerMsg::GroupState(g) => self.view.group = g,
            ServerMsg::GroupList(l) => self.view.groups = l,
            ServerMsg::Message(t) => {
                self.view.toast = t;
                self.toast_at = Some(Instant::now());
            }
            ServerMsg::PlayerFlags(list) => {
                for (uuid, f) in list {
                    self.flags.insert(uuid, f);
                }
            }
        }
    }

    fn connect(&mut self, h: &Hello, server_host: &str) {
        if h.version != PROTOCOL_VERSION {
            self.view.status = format!("Server voice version {} not supported", h.version);
            return;
        }
        self.view.groups_enabled = h.flags & 1 != 0;
        self.range = h.range;
        let host = if h.host.is_empty() {
            server_host
        } else {
            &h.host
        };
        // A new HELLO (the server resends it) replaces the old session.
        self.conn = None;
        let shared = Arc::new(Shared::default());
        match start_connection(shared.clone(), host, h) {
            Ok(()) => {
                self.conn = Some(Conn { shared });
                self.view.status = "Connecting...".into();
                self.last_flags = None;
            }
            Err(e) => self.view.status = e,
        }
    }

    /// Applies the settings every tick and sends changed flags.
    pub fn tick(&mut self, s: &VoiceSettingsView) {
        if let Some(c) = &self.conn {
            let sh = &c.shared;
            sh.mic_on.store(s.mic && s.enabled, Ordering::Relaxed);
            sh.sound_on.store(s.sound && s.enabled, Ordering::Relaxed);
            sh.mic_percent
                .store(u32::from(s.mic_volume), Ordering::Relaxed);
            sh.speaker_percent
                .store(u32::from(s.speaker_volume), Ordering::Relaxed);
            let err = sh.error.lock().map(|e| e.clone()).unwrap_or_default();
            self.view.status = if !err.is_empty() {
                err
            } else if sh.connected.load(Ordering::Relaxed) {
                "Connected".into()
            } else {
                "Connecting...".into()
            };
            if sh.connected.load(Ordering::Relaxed) {
                if !self.listed {
                    self.listed = true;
                    self.outgoing.push(msg_group_list());
                }
                let flags = (if s.mic { 0 } else { FLAG_MUTED })
                    | (if s.sound && s.enabled { 0 } else { FLAG_OFF });
                if self.last_flags != Some(flags) {
                    self.last_flags = Some(flags);
                    self.outgoing.push(msg_set_flags(flags));
                }
            }
        }
        if let Some(at) = self.toast_at
            && at.elapsed() > Duration::from_secs(6)
        {
            self.toast_at = None;
            self.view.toast.clear();
        }
    }
}

fn start_connection(shared: Arc<Shared>, host: &str, h: &Hello) -> Result<(), String> {
    let addr = (host, h.udp_port)
        .to_socket_addrs()
        .map_err(|_| format!("Cannot find voice server {host}"))?
        .find(|a| a.is_ipv4())
        .ok_or_else(|| format!("Cannot find voice server {host}"))?;
    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("Voice socket: {e}"))?;
    socket
        .connect(addr)
        .map_err(|e| format!("Voice connect: {e}"))?;
    let _ = socket.set_read_timeout(Some(Duration::from_millis(200)));
    let socket = Arc::new(socket);
    let counter = Arc::new(AtomicU64::new(0));
    let key = h.key;
    let session = h.session;

    // Network thread: pings and incoming audio.
    {
        let (shared, socket, counter) = (shared.clone(), socket.clone(), counter.clone());
        std::thread::Builder::new()
            .name("voice-net".into())
            .spawn(move || {
                let mut last_ping: Option<Instant> = None;
                let mut buf = [0u8; 2048];
                while !shared.stop.load(Ordering::Relaxed) {
                    let every = if shared.connected.load(Ordering::Relaxed) {
                        Duration::from_secs(5)
                    } else {
                        Duration::from_secs(1)
                    };
                    if last_ping.is_none_or(|t| t.elapsed() >= every) {
                        last_ping = Some(Instant::now());
                        let ts = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_millis() as u64)
                            .unwrap_or(0);
                        let n = counter.fetch_add(1, Ordering::Relaxed);
                        let _ =
                            socket.send(&seal(&key, 0, UDP_PING, session, n, &ts.to_be_bytes()));
                    }
                    let Ok(len) = socket.recv(&mut buf) else {
                        continue;
                    };
                    let Some((ptype, sess, body)) = open(&key, 1, &buf[..len]) else {
                        continue;
                    };
                    if sess != session {
                        continue;
                    }
                    match ptype {
                        UDP_PONG => shared.connected.store(true, Ordering::Relaxed),
                        UDP_AUDIO_DOWN => {
                            if !shared.sound_on.load(Ordering::Relaxed) {
                                continue;
                            }
                            if let Some((sender, gain, _mode, frame)) = parse_audio_down(&body)
                                && let Some(pcm) = adpcm_decode(frame)
                                && let Ok(mut p) = shared.playback.lock()
                            {
                                p.push(sender, gain, &pcm);
                            }
                        }
                        _ => {}
                    }
                }
            })
            .map_err(|e| format!("Voice thread: {e}"))?;
    }

    // Audio thread: owns the (non-Send) cpal streams.
    #[cfg(feature = "audio")]
    {
        let shared2 = shared.clone();
        std::thread::Builder::new()
            .name("voice-audio".into())
            .spawn(move || audio_thread(shared2, socket, counter, key, session))
            .map_err(|e| format!("Voice thread: {e}"))?;
    }
    #[cfg(not(feature = "audio"))]
    {
        let _ = (socket, counter);
        if let Ok(mut e) = shared.error.lock() {
            *e = "No audio in this build".into();
        }
    }
    Ok(())
}

// ───────────────────────────── audio devices ─────────────────────────────

#[cfg(feature = "audio")]
fn audio_thread(
    shared: Arc<Shared>,
    socket: Arc<UdpSocket>,
    counter: Arc<AtomicU64>,
    key: [u8; 32],
    session: u32,
) {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let host = cpal::default_host();
    let mut keep: Vec<cpal::Stream> = Vec::new();
    let candidates: [(u32, bool); 4] = [
        (16_000, true),
        (16_000, false),
        (48_000, true),
        (44_100, true),
    ];

    // Speaker.
    if let Some(dev) = host.default_output_device() {
        for (rate, short) in candidates {
            let cfg = cpal::StreamConfig {
                channels: 1,
                sample_rate: cpal::SampleRate(rate),
                buffer_size: cpal::BufferSize::Default,
            };
            let opened = if short {
                open_output::<i16>(&dev, &cfg, shared.clone())
            } else {
                open_output::<f32>(&dev, &cfg, shared.clone())
            };
            if let Ok(s) = opened
                && s.play().is_ok()
            {
                keep.push(s);
                break;
            }
        }
    }
    // Microphone.
    let mut mic_ok = false;
    if let Some(dev) = host.default_input_device() {
        for (rate, short) in candidates {
            let cfg = cpal::StreamConfig {
                channels: 1,
                sample_rate: cpal::SampleRate(rate),
                buffer_size: cpal::BufferSize::Default,
            };
            let sink = MicSink::new(
                shared.clone(),
                socket.clone(),
                counter.clone(),
                key,
                session,
                rate,
            );
            let opened = if short {
                open_input::<i16>(&dev, &cfg, sink)
            } else {
                open_input::<f32>(&dev, &cfg, sink)
            };
            if let Ok(s) = opened
                && s.play().is_ok()
            {
                keep.push(s);
                mic_ok = true;
                break;
            }
        }
    }
    if !mic_ok && let Ok(mut e) = shared.error.lock() {
        *e = "Microphone blocked: allow it in Settings".into();
    }
    while !shared.stop.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(100));
    }
    drop(keep);
}

#[cfg(feature = "audio")]
fn open_output<T>(
    dev: &cpal::Device,
    cfg: &cpal::StreamConfig,
    shared: Arc<Shared>,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    T: cpal::SizedSample + cpal::FromSample<f32>,
{
    use cpal::traits::DeviceTrait;
    let rate = cfg.sample_rate.0;
    let mut up = Upsampler::default();
    let mut src: Vec<f32> = Vec::new();
    let mut dst: Vec<f32> = Vec::new();
    dev.build_output_stream(
        cfg,
        move |data: &mut [T], _| {
            let n = data.len();
            let volume = if shared.sound_on.load(Ordering::Relaxed) {
                shared.speaker_percent.load(Ordering::Relaxed) as f32 / 100.0
            } else {
                0.0
            };
            let need = up.needed(n, rate);
            match shared.playback.try_lock() {
                Ok(mut p) => p.mix(need, volume, &mut src),
                Err(_) => {
                    src.clear();
                    src.resize(need, 0.0);
                }
            }
            dst.clear();
            dst.resize(n, 0.0);
            up.run(&src, rate, &mut dst);
            for (o, s) in data.iter_mut().zip(&dst) {
                *o = T::from_sample(*s);
            }
        },
        |e| log::warn!("voice output: {e}"),
        None,
    )
}

#[cfg(feature = "audio")]
fn open_input<T>(
    dev: &cpal::Device,
    cfg: &cpal::StreamConfig,
    mut sink: MicSink,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    T: cpal::SizedSample,
    f32: cpal::FromSample<T>,
{
    use cpal::traits::DeviceTrait;
    let mut buf: Vec<f32> = Vec::new();
    dev.build_input_stream(
        cfg,
        move |data: &[T], _| {
            buf.clear();
            buf.extend(data.iter().map(|s| cpal::Sample::to_sample::<f32>(*s)));
            sink.feed(&buf);
        },
        |e| log::warn!("voice input: {e}"),
        None,
    )
}

/// Turns microphone samples into encrypted audio packets.
pub struct MicSink {
    shared: Arc<Shared>,
    socket: Arc<UdpSocket>,
    counter: Arc<AtomicU64>,
    key: [u8; 32],
    session: u32,
    rate: u32,
    down: Downsampler,
    pcm: Vec<i16>,
    enc: AdpcmEncoder,
    seq: u32,
    hang: u32,
}

/// Loudness (RMS, 16-bit scale) above which speech is assumed.
const VOICE_THRESHOLD: f32 = 450.0;
/// Frames (20 ms each) kept sending after the voice drops.
const HANGOVER: u32 = 12;

impl MicSink {
    fn new(
        shared: Arc<Shared>,
        socket: Arc<UdpSocket>,
        counter: Arc<AtomicU64>,
        key: [u8; 32],
        session: u32,
        rate: u32,
    ) -> Self {
        Self {
            shared,
            socket,
            counter,
            key,
            session,
            rate,
            down: Downsampler::default(),
            pcm: Vec::new(),
            enc: AdpcmEncoder::default(),
            seq: 0,
            hang: 0,
        }
    }

    fn feed(&mut self, samples: &[f32]) {
        self.down.run(samples, self.rate, &mut self.pcm);
        while self.pcm.len() >= FRAME_SAMPLES {
            let frame: Vec<i16> = self.pcm.drain(..FRAME_SAMPLES).collect();
            if !self.shared.mic_on.load(Ordering::Relaxed)
                || !self.shared.connected.load(Ordering::Relaxed)
            {
                self.hang = 0;
                self.shared.self_talking.store(false, Ordering::Relaxed);
                continue;
            }
            let gain = self.shared.mic_percent.load(Ordering::Relaxed) as f32 / 100.0;
            let frame: Vec<i16> = frame
                .iter()
                .map(|&s| (f32::from(s) * gain).clamp(-32768.0, 32767.0) as i16)
                .collect();
            let rms = (frame
                .iter()
                .map(|&s| f32::from(s) * f32::from(s))
                .sum::<f32>()
                / FRAME_SAMPLES as f32)
                .sqrt();
            if rms >= VOICE_THRESHOLD {
                self.hang = HANGOVER;
            } else if self.hang > 0 {
                self.hang -= 1;
            }
            let talking = self.hang > 0;
            self.shared.self_talking.store(talking, Ordering::Relaxed);
            if !talking {
                continue;
            }
            let body = audio_up_body(self.seq, &self.enc.encode(&frame));
            self.seq = self.seq.wrapping_add(1);
            let n = self.counter.fetch_add(1, Ordering::Relaxed);
            let _ = self
                .socket
                .send(&seal(&self.key, 0, UDP_AUDIO_UP, self.session, n, &body));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_vector_matches_the_plugin() {
        let key: [u8; 32] = std::array::from_fn(|i| i as u8);
        let nonce = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];
        let cipher = ChaCha20Poly1305::new(Key::from_slice(&key));
        let out = cipher
            .encrypt(
                Nonce::from_slice(&nonce),
                Payload {
                    msg: b"volt",
                    aad: &[1, 1, 0, 0, 0, 5],
                },
            )
            .unwrap();
        let hex: String = out.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hex, "1f3310adcc808552129af0f5280bd7c3d386894a");
    }

    #[test]
    fn seal_open_round_trip_and_direction() {
        let key = [7u8; 32];
        let p = seal(&key, 0, UDP_PING, 42, 9, b"hello");
        let (t, s, body) = open(&key, 0, &p).unwrap();
        assert_eq!((t, s, body.as_slice()), (UDP_PING, 42, &b"hello"[..]));
        assert!(open(&key, 1, &p).is_none());
        let mut bad = p.clone();
        *bad.last_mut().unwrap() ^= 1;
        assert!(open(&key, 0, &bad).is_none());
        assert!(open(&[8u8; 32], 0, &p).is_none());
    }

    #[test]
    fn adpcm_round_trips_a_tone_closely() {
        let pcm: Vec<i16> = (0..FRAME_SAMPLES * 4)
            .map(|i| ((i as f32 * 0.2).sin() * 8000.0) as i16)
            .collect();
        let mut enc = AdpcmEncoder::default();
        let mut worst = 0i32;
        for (n, chunk) in pcm.chunks(FRAME_SAMPLES).enumerate() {
            let frame = enc.encode(chunk);
            assert_eq!(frame.len(), 3 + FRAME_SAMPLES / 2);
            let dec = adpcm_decode(&frame).unwrap();
            assert_eq!(dec.len(), FRAME_SAMPLES);
            if n >= 1 {
                for (a, b) in chunk.iter().zip(&dec) {
                    worst = worst.max((i32::from(*a) - i32::from(*b)).abs());
                }
            }
        }
        assert!(worst < 1200, "worst error {worst}");
    }

    #[test]
    fn parses_hello_and_group_state() {
        let mut d = vec![0x01, 1, 0x5F, 0x90];
        d.extend_from_slice(&7u32.to_be_bytes());
        d.extend_from_slice(&[9u8; 32]);
        d.extend_from_slice(&[1, 0, 48, 1]);
        put_string(&mut d, "play.example.com");
        match parse_server(&d) {
            Some(ServerMsg::Hello(h)) => {
                assert_eq!(h.udp_port, 24464);
                assert_eq!(h.session, 7);
                assert_eq!(h.range, 48);
                assert_eq!(h.host, "play.example.com");
            }
            other => panic!("{other:?}"),
        }
        let mut g = vec![0x02, 1];
        put_string(&mut g, "Team");
        g.extend_from_slice(&[1, 1]);
        g.extend_from_slice(&5u128.to_be_bytes());
        put_string(&mut g, "Steve");
        match parse_server(&g) {
            Some(ServerMsg::GroupState(Some(info))) => {
                assert_eq!(info.name, "Team");
                assert!(info.has_password);
                assert_eq!(info.members, vec![(5, "Steve".to_string())]);
            }
            other => panic!("{other:?}"),
        }
        assert!(parse_server(&[0x7F]).is_none());
        assert!(parse_server(&[0x02]).is_none());
    }

    #[test]
    fn playback_waits_for_a_prebuffer_then_mixes() {
        let mut p = Playback::default();
        let frame = vec![1000i16; FRAME_SAMPLES];
        p.push(1, 255, &frame);
        let mut out = Vec::new();
        p.mix(FRAME_SAMPLES, 1.0, &mut out);
        assert!(out.iter().all(|s| *s == 0.0), "still buffering");
        p.push(1, 255, &frame);
        p.push(1, 255, &frame);
        p.mix(10, 1.0, &mut out);
        assert!(out[0] > 0.02 && out[0] < 0.04);
        assert!(p.talking(1) && !p.talking(2));
    }

    #[test]
    fn resamplers_keep_the_length_ratio() {
        let mut down = Downsampler::default();
        let mut out = Vec::new();
        down.run(&vec![0.5; 4800], 48_000, &mut out);
        assert_eq!(out.len(), 1600);
        let mut up = Upsampler::default();
        let src = vec![0.25f32; up.needed(480, 48_000)];
        let mut dst = vec![0.0; 480];
        up.run(&src, 48_000, &mut dst);
        assert!(dst.iter().skip(8).all(|s| (*s - 0.25).abs() < 1e-3));
    }

    /// A fake plugin on loopback: the client pings, gets a PONG, then audio
    /// relayed to it shows the sender as talking.
    #[test]
    fn talks_to_a_loopback_server() {
        let server = UdpSocket::bind("127.0.0.1:0").unwrap();
        server
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let port = server.local_addr().unwrap().port();
        let key = [3u8; 32];
        let mut hello = vec![0x01, 1];
        hello.extend_from_slice(&port.to_be_bytes());
        hello.extend_from_slice(&77u32.to_be_bytes());
        hello.extend_from_slice(&key);
        hello.extend_from_slice(&[1, 0, 48, 1]);
        put_string(&mut hello, "127.0.0.1");
        let mut client = VoiceClient::new();
        client.on_control(&hello, "ignored.example");
        let settings = VoiceSettingsView {
            enabled: true,
            mic: true,
            sound: true,
            mic_volume: 100,
            speaker_volume: 100,
        };
        client.tick(&settings);

        let mut buf = [0u8; 2048];
        let (len, from) = server.recv_from(&mut buf).unwrap();
        let (t, sess, body) = open(&key, 0, &buf[..len]).unwrap();
        assert_eq!((t, sess), (UDP_PING, 77));
        server
            .send_to(&seal(&key, 1, UDP_PONG, 77, 0, &body), from)
            .unwrap();

        let speaker = 0xABCDu128;
        let frame = AdpcmEncoder::default().encode(&[1500i16; FRAME_SAMPLES]);
        for seq in 0..4u32 {
            let mut b = speaker.to_be_bytes().to_vec();
            b.push(1);
            b.extend_from_slice(&seq.to_be_bytes());
            b.extend_from_slice(&[255, 0]);
            b.extend_from_slice(&frame);
            server
                .send_to(
                    &seal(&key, 1, UDP_AUDIO_DOWN, 77, u64::from(seq) + 1, &b),
                    from,
                )
                .unwrap();
        }
        let start = Instant::now();
        while !client.is_talking(speaker) && start.elapsed() < Duration::from_secs(3) {
            client.tick(&settings);
            std::thread::sleep(Duration::from_millis(20));
        }
        client.tick(&settings);
        assert!(client.connected());
        assert!(client.is_talking(speaker));
        assert!(!client.is_talking(1));
        // On connect the client asks for the group list and sends its flags.
        let out = client.take_outgoing();
        assert!(out.contains(&msg_group_list()));
        assert!(out.contains(&msg_set_flags(0)));
        client.disconnect();
    }

    #[test]
    fn group_commands_encode_as_specified() {
        assert_eq!(msg_group_leave(), vec![0x12]);
        assert_eq!(msg_set_flags(3), vec![0x14, 3]);
        let c = msg_group_create("ab", "");
        assert_eq!(c, vec![0x10, 0, 2, b'a', b'b', 0, 0]);
    }
}
