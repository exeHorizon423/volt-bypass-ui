package dev.volt.voice.core;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.nio.charset.StandardCharsets;
import java.util.List;
import java.util.UUID;
import org.junit.jupiter.api.Test;

class WireAndControlTest {
    @Test
    void primitivesRoundTrip() {
        UUID id = UUID.fromString("00112233-4455-6677-8899-aabbccddeeff");
        byte[] b = new Wire.Writer().u8(255).u16(0xABCD).u32(0xFFFFFFFFL).u64(0x0102030405060708L).uuid(id)
                .string("héllo").toByteArray();
        Wire.Reader r = new Wire.Reader(b);
        assertEquals(255, r.u8());
        assertEquals(0xABCD, r.u16());
        assertEquals(0xFFFFFFFFL, r.u32());
        assertEquals(0x0102030405060708L, r.u64());
        assertEquals(id, r.uuid());
        assertEquals("héllo", r.string());
        assertEquals(0, r.remaining());
    }

    @Test
    void bigEndianBytes() {
        assertArrayEquals(new byte[] {0x12, 0x34}, new Wire.Writer().u16(0x1234).toByteArray());
        assertArrayEquals(new byte[] {1, 2, 3, 4}, new Wire.Writer().u32(0x01020304L).toByteArray());
    }

    @Test
    void stringsAreCappedAt64BytesOnWrite() {
        String s = "é".repeat(50); // 100 bytes
        byte[] b = new Wire.Writer().string(s).toByteArray();
        Wire.Reader r = new Wire.Reader(b);
        String back = r.string();
        assertEquals(64, back.getBytes(StandardCharsets.UTF_8).length);
        assertEquals("é".repeat(32), back);
    }

    @Test
    void readingBadStringsFails() {
        byte[] tooLong = new Wire.Writer().u16(65).bytes(new byte[65]).toByteArray();
        assertThrows(Wire.DecodeException.class, () -> new Wire.Reader(tooLong).string());
        byte[] truncated = new Wire.Writer().u16(5).bytes(new byte[2]).toByteArray();
        assertThrows(Wire.DecodeException.class, () -> new Wire.Reader(truncated).string());
        byte[] badUtf8 = new Wire.Writer().u16(1).u8(0xFF).toByteArray();
        assertThrows(Wire.DecodeException.class, () -> new Wire.Reader(badUtf8).string());
    }

    @Test
    void helloLayout() {
        byte[] key = new byte[32];
        for (int i = 0; i < 32; i++) {
            key[i] = (byte) (i + 1);
        }
        byte[] h = ControlCodec.hello(24454, 0xCAFEBABEL, key, 48, true, "play.example.com");
        Wire.Reader r = new Wire.Reader(h);
        assertEquals(0x01, r.u8());
        assertEquals(1, r.u8()); // version
        assertEquals(24454, r.u16());
        assertEquals(0xCAFEBABEL, r.u32());
        assertArrayEquals(key, r.bytes(32));
        assertEquals(1, r.u8()); // codec
        assertEquals(48, r.u16());
        assertEquals(1, r.u8()); // flags
        assertEquals("play.example.com", r.string());
        assertEquals(0, r.remaining());
        assertEquals(0, new Wire.Reader(ControlCodec.hello(1, 1, key, 1, false, ""), 1 + 1 + 2 + 4 + 32 + 1 + 2, 1).u8());
    }

    @Test
    void groupStateLayout() {
        UUID a = new UUID(1, 2);
        UUID b = new UUID(3, 4);
        byte[] g = ControlCodec.groupState("Team", true,
                List.of(new ControlCodec.GroupMember(a, "Alice"), new ControlCodec.GroupMember(b, "Bob")));
        Wire.Reader r = new Wire.Reader(g);
        assertEquals(0x02, r.u8());
        assertEquals(1, r.u8());
        assertEquals("Team", r.string());
        assertEquals(1, r.u8());
        assertEquals(2, r.u8());
        assertEquals(a, r.uuid());
        assertEquals("Alice", r.string());
        assertEquals(b, r.uuid());
        assertEquals("Bob", r.string());
        assertEquals(0, r.remaining());
        assertArrayEquals(new byte[] {0x02, 0}, ControlCodec.groupState(null, false, List.of()));
    }

    @Test
    void groupListMessageAndFlagsLayout() {
        byte[] l = ControlCodec.groupList(List.of(new ControlCodec.GroupSummary("A", false, 3),
                new ControlCodec.GroupSummary("B", true, 1)));
        Wire.Reader r = new Wire.Reader(l);
        assertEquals(0x03, r.u8());
        assertEquals(2, r.u16());
        assertEquals("A", r.string());
        assertEquals(0, r.u8());
        assertEquals(3, r.u8());
        assertEquals("B", r.string());
        assertEquals(1, r.u8());
        assertEquals(1, r.u8());

        Wire.Reader m = new Wire.Reader(ControlCodec.message("Wrong password"));
        assertEquals(0x04, m.u8());
        assertEquals("Wrong password", m.string());

        UUID id = new UUID(9, 9);
        Wire.Reader f = new Wire.Reader(ControlCodec.playerFlags(List.of(new ControlCodec.FlagEntry(id, 0xFF))));
        assertEquals(0x05, f.u8());
        assertEquals(1, f.u16());
        assertEquals(id, f.uuid());
        assertEquals(3, f.u8()); // masked to the two defined bits
    }

    @Test
    void decodesClientMessages() {
        byte[] create = new Wire.Writer().u8(0x10).string("Team").string("pw").toByteArray();
        ControlCodec.GroupCreate gc = assertInstanceOf(ControlCodec.GroupCreate.class, ControlCodec.decodeClient(create));
        assertEquals("Team", gc.name());
        assertEquals("pw", gc.password());

        byte[] join = new Wire.Writer().u8(0x11).string("Team").string("").toByteArray();
        ControlCodec.GroupJoin gj = assertInstanceOf(ControlCodec.GroupJoin.class, ControlCodec.decodeClient(join));
        assertEquals("", gj.password());

        assertInstanceOf(ControlCodec.GroupLeave.class, ControlCodec.decodeClient(new byte[] {0x12}));
        assertInstanceOf(ControlCodec.GroupListReq.class, ControlCodec.decodeClient(new byte[] {0x13}));
        ControlCodec.SetFlags sf = assertInstanceOf(ControlCodec.SetFlags.class, ControlCodec.decodeClient(new byte[] {0x14, 0x03}));
        assertEquals(3, sf.flags());
        assertTrue(true);
    }

    @Test
    void malformedClientMessagesAreNull() {
        assertNull(ControlCodec.decodeClient(new byte[0]));
        assertNull(ControlCodec.decodeClient(new byte[] {0x7F}));
        assertNull(ControlCodec.decodeClient(new byte[] {0x14})); // missing flags
        assertNull(ControlCodec.decodeClient(new byte[] {0x10, 0, 5, 'a'})); // truncated string
        assertFalse(ControlCodec.decodeClient(new byte[] {0x12, 1, 2, 3}) == null); // trailing bytes ignored
    }
}
