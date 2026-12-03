package dev.volt.voice.core;

import java.io.ByteArrayOutputStream;
import java.nio.ByteBuffer;
import java.nio.CharBuffer;
import java.nio.charset.CharacterCodingException;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.UUID;

/** Big-endian primitives of the Volt Voice protocol. No Bukkit types in here. */
public final class Wire {
    /** A string is a u16 byte length followed by at most this many UTF-8 bytes. */
    public static final int MAX_STRING_BYTES = 64;

    private Wire() {}

    /** Thrown for any malformed input; callers drop the message silently. */
    public static final class DecodeException extends RuntimeException {
        public DecodeException(String message) {
            super(message, null, false, false);
        }
    }

    /** UTF-8 byte length of {@code s}. */
    public static int utf8Length(String s) {
        return s.getBytes(StandardCharsets.UTF_8).length;
    }

    /** Cuts {@code s} to at most {@code maxBytes} UTF-8 bytes without splitting a character. */
    public static String truncateUtf8(String s, int maxBytes) {
        byte[] b = s.getBytes(StandardCharsets.UTF_8);
        if (b.length <= maxBytes) {
            return s;
        }
        int end = maxBytes;
        while (end > 0 && (b[end] & 0xC0) == 0x80) {
            end--;
        }
        return new String(b, 0, end, StandardCharsets.UTF_8);
    }

    public static final class Writer {
        private final ByteArrayOutputStream out = new ByteArrayOutputStream(64);

        public Writer u8(int v) {
            out.write(v & 0xFF);
            return this;
        }

        public Writer u16(int v) {
            out.write((v >>> 8) & 0xFF);
            out.write(v & 0xFF);
            return this;
        }

        public Writer u32(long v) {
            out.write((int) (v >>> 24) & 0xFF);
            out.write((int) (v >>> 16) & 0xFF);
            out.write((int) (v >>> 8) & 0xFF);
            out.write((int) v & 0xFF);
            return this;
        }

        public Writer u64(long v) {
            u32(v >>> 32);
            u32(v & 0xFFFFFFFFL);
            return this;
        }

        public Writer bytes(byte[] b) {
            out.write(b, 0, b.length);
            return this;
        }

        public Writer bytes(byte[] b, int off, int len) {
            out.write(b, off, len);
            return this;
        }

        public Writer uuid(UUID id) {
            u64(id.getMostSignificantBits());
            u64(id.getLeastSignificantBits());
            return this;
        }

        /** Writes a protocol string, truncating to 64 bytes if needed. */
        public Writer string(String s) {
            byte[] b = truncateUtf8(s, MAX_STRING_BYTES).getBytes(StandardCharsets.UTF_8);
            u16(b.length);
            return bytes(b);
        }

        public byte[] toByteArray() {
            return out.toByteArray();
        }
    }

    public static final class Reader {
        private final byte[] data;
        private int pos;
        private final int end;

        public Reader(byte[] data) {
            this(data, 0, data.length);
        }

        public Reader(byte[] data, int off, int len) {
            this.data = data;
            this.pos = off;
            this.end = off + len;
        }

        public int remaining() {
            return end - pos;
        }

        private void need(int n) {
            if (end - pos < n) {
                throw new DecodeException("truncated");
            }
        }

        public int u8() {
            need(1);
            return data[pos++] & 0xFF;
        }

        public int u16() {
            need(2);
            int v = ((data[pos] & 0xFF) << 8) | (data[pos + 1] & 0xFF);
            pos += 2;
            return v;
        }

        public long u32() {
            need(4);
            long v = ((long) (data[pos] & 0xFF) << 24)
                    | ((data[pos + 1] & 0xFF) << 16)
                    | ((data[pos + 2] & 0xFF) << 8)
                    | (data[pos + 3] & 0xFF);
            pos += 4;
            return v;
        }

        public long u64() {
            long hi = u32();
            long lo = u32();
            return (hi << 32) | lo;
        }

        public UUID uuid() {
            long msb = u64();
            long lsb = u64();
            return new UUID(msb, lsb);
        }

        public byte[] bytes(int n) {
            need(n);
            byte[] b = new byte[n];
            System.arraycopy(data, pos, b, 0, n);
            pos += n;
            return b;
        }

        public byte[] rest() {
            return bytes(remaining());
        }

        /** Reads a protocol string; more than 64 bytes or invalid UTF-8 is an error. */
        public String string() {
            int len = u16();
            if (len > MAX_STRING_BYTES) {
                throw new DecodeException("string too long");
            }
            need(len);
            try {
                CharBuffer cb = StandardCharsets.UTF_8
                        .newDecoder()
                        .onMalformedInput(CodingErrorAction.REPORT)
                        .onUnmappableCharacter(CodingErrorAction.REPORT)
                        .decode(ByteBuffer.wrap(data, pos, len));
                pos += len;
                return cb.toString();
            } catch (CharacterCodingException e) {
                throw new DecodeException("bad utf-8");
            }
        }
    }
}
