package dev.volt.voice.core;

/** Constants of docs/voice-protocol.md, version 1. */
public final class Protocol {
    private Protocol() {}

    public static final String CHANNEL = "volt:voice";
    public static final int VERSION = 1;
    public static final int CODEC_ADPCM = 1;

    // Control channel, server to client.
    public static final int S_HELLO = 0x01;
    public static final int S_GROUP_STATE = 0x02;
    public static final int S_GROUP_LIST = 0x03;
    public static final int S_MESSAGE = 0x04;
    public static final int S_PLAYER_FLAGS = 0x05;

    // Control channel, client to server.
    public static final int C_GROUP_CREATE = 0x10;
    public static final int C_GROUP_JOIN = 0x11;
    public static final int C_GROUP_LEAVE = 0x12;
    public static final int C_GROUP_LIST_REQ = 0x13;
    public static final int C_SET_FLAGS = 0x14;

    // HELLO flags
    public static final int HELLO_GROUPS = 0x01;

    // Player flags
    public static final int FLAG_MUTED = 0x01;
    public static final int FLAG_VOICE_OFF = 0x02;
    public static final int FLAG_MASK = 0x03;

    // UDP
    public static final int UDP_PING = 0x01;
    public static final int UDP_PONG = 0x02;
    public static final int UDP_AUDIO_UP = 0x10;
    public static final int UDP_AUDIO_DOWN = 0x11;
    public static final int UDP_HEADER = 6;
    public static final int NONCE_LEN = 12;
    public static final int TAG_LEN = 16;
    public static final int MAX_PACKET = 1200;
    public static final int DIR_CLIENT_TO_SERVER = 0x00;
    public static final int DIR_SERVER_TO_CLIENT = 0x01;

    public static final int MODE_NEARBY = 0;
    public static final int MODE_GROUP = 1;

    /** Upper bound for group name length in characters (config can only lower it). */
    public static final int MAX_NAME_CHARS = 32;
}
