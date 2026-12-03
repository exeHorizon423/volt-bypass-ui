package dev.volt.voice.core;

import java.util.List;
import java.util.UUID;

/** Encoders for server-to-client control messages, decoder for client-to-server ones. */
public final class ControlCodec {
    private ControlCodec() {}

    public record GroupMember(UUID id, String name) {}

    public record GroupSummary(String name, boolean hasPassword, int members) {}

    public record FlagEntry(UUID id, int flags) {}

    public static byte[] hello(int udpPort, long sessionId, byte[] key, int range, boolean groups, String host) {
        if (key.length != 32) {
            throw new IllegalArgumentException("key must be 32 bytes");
        }
        return new Wire.Writer()
                .u8(Protocol.S_HELLO)
                .u8(Protocol.VERSION)
                .u16(udpPort)
                .u32(sessionId)
                .bytes(key)
                .u8(Protocol.CODEC_ADPCM)
                .u16(Math.max(0, Math.min(65535, range)))
                .u8(groups ? Protocol.HELLO_GROUPS : 0)
                .string(host)
                .toByteArray();
    }

    /** {@code name == null} means "not in a group". */
    public static byte[] groupState(String name, boolean hasPassword, List<GroupMember> members) {
        Wire.Writer w = new Wire.Writer().u8(Protocol.S_GROUP_STATE);
        if (name == null) {
            return w.u8(0).toByteArray();
        }
        int n = Math.min(255, members.size());
        w.u8(1).string(name).u8(hasPassword ? 1 : 0).u8(n);
        for (int i = 0; i < n; i++) {
            w.uuid(members.get(i).id()).string(members.get(i).name());
        }
        return w.toByteArray();
    }

    public static byte[] groupList(List<GroupSummary> groups) {
        int n = Math.min(65535, groups.size());
        Wire.Writer w = new Wire.Writer().u8(Protocol.S_GROUP_LIST).u16(n);
        for (int i = 0; i < n; i++) {
            GroupSummary g = groups.get(i);
            w.string(g.name()).u8(g.hasPassword() ? 1 : 0).u8(Math.min(255, g.members()));
        }
        return w.toByteArray();
    }

    public static byte[] message(String text) {
        return new Wire.Writer().u8(Protocol.S_MESSAGE).string(text).toByteArray();
    }

    public static byte[] playerFlags(List<FlagEntry> entries) {
        int n = Math.min(65535, entries.size());
        Wire.Writer w = new Wire.Writer().u8(Protocol.S_PLAYER_FLAGS).u16(n);
        for (int i = 0; i < n; i++) {
            w.uuid(entries.get(i).id()).u8(entries.get(i).flags() & Protocol.FLAG_MASK);
        }
        return w.toByteArray();
    }

    // ---- client to server ----

    public sealed interface ClientMessage permits GroupCreate, GroupJoin, GroupLeave, GroupListReq, SetFlags {}

    public record GroupCreate(String name, String password) implements ClientMessage {}

    public record GroupJoin(String name, String password) implements ClientMessage {}

    public record GroupLeave() implements ClientMessage {}

    public record GroupListReq() implements ClientMessage {}

    public record SetFlags(int flags) implements ClientMessage {}

    /** Returns the decoded message, or {@code null} for anything malformed or unknown. */
    public static ClientMessage decodeClient(byte[] payload) {
        try {
            Wire.Reader r = new Wire.Reader(payload);
            int type = r.u8();
            switch (type) {
                case Protocol.C_GROUP_CREATE: {
                    String name = r.string();
                    String pw = r.string();
                    return new GroupCreate(name, pw);
                }
                case Protocol.C_GROUP_JOIN: {
                    String name = r.string();
                    String pw = r.string();
                    return new GroupJoin(name, pw);
                }
                case Protocol.C_GROUP_LEAVE:
                    return new GroupLeave();
                case Protocol.C_GROUP_LIST_REQ:
                    return new GroupListReq();
                case Protocol.C_SET_FLAGS:
                    return new SetFlags(r.u8() & Protocol.FLAG_MASK);
                default:
                    return null;
            }
        } catch (Wire.DecodeException e) {
            return null;
        }
    }
}
