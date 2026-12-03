package dev.volt.voice.core;

import java.security.GeneralSecurityException;
import javax.crypto.Cipher;
import javax.crypto.spec.IvParameterSpec;
import javax.crypto.spec.SecretKeySpec;

/**
 * UDP packet framing and ChaCha20-Poly1305 (JDK provider).
 *
 * <pre>u8 version, u8 type, u32 sessionId, 12 bytes nonce, ciphertext, 16 byte tag</pre>
 * The AAD is the first 6 bytes.
 */
public final class UdpCrypto {
    private UdpCrypto() {}

    public record Opened(int type, byte[] nonce, byte[] plaintext) {}

    /** Nonce: direction byte, 3 zero bytes, then an 8 byte big-endian counter. */
    public static byte[] nonce(int direction, long counter) {
        byte[] n = new byte[Protocol.NONCE_LEN];
        n[0] = (byte) direction;
        for (int i = 0; i < 8; i++) {
            n[11 - i] = (byte) (counter >>> (8 * i));
        }
        return n;
    }

    /** Session id of a raw packet, or -1 if it is too short or has another version. */
    public static long peekSessionId(byte[] data, int len) {
        if (len < Protocol.UDP_HEADER + Protocol.NONCE_LEN + Protocol.TAG_LEN) {
            return -1;
        }
        if ((data[0] & 0xFF) != Protocol.VERSION) {
            return -1;
        }
        return ((long) (data[2] & 0xFF) << 24)
                | ((data[3] & 0xFF) << 16)
                | ((data[4] & 0xFF) << 8)
                | (data[5] & 0xFF);
    }

    public static byte[] seal(byte[] key, int type, long sessionId, byte[] nonce, byte[] plaintext) {
        byte[] header = new byte[Protocol.UDP_HEADER];
        header[0] = (byte) Protocol.VERSION;
        header[1] = (byte) type;
        header[2] = (byte) (sessionId >>> 24);
        header[3] = (byte) (sessionId >>> 16);
        header[4] = (byte) (sessionId >>> 8);
        header[5] = (byte) sessionId;
        byte[] ct = encrypt(key, nonce, header, plaintext);
        byte[] out = new byte[Protocol.UDP_HEADER + Protocol.NONCE_LEN + ct.length];
        System.arraycopy(header, 0, out, 0, Protocol.UDP_HEADER);
        System.arraycopy(nonce, 0, out, Protocol.UDP_HEADER, Protocol.NONCE_LEN);
        System.arraycopy(ct, 0, out, Protocol.UDP_HEADER + Protocol.NONCE_LEN, ct.length);
        return out;
    }

    /**
     * Opens a client-to-server packet. Returns null for any failure (wrong version,
     * wrong direction byte, bad tag); callers drop those silently.
     */
    public static Opened openFromClient(byte[] key, byte[] data, int len) {
        if (peekSessionId(data, len) < 0) {
            return null;
        }
        int nonceOff = Protocol.UDP_HEADER;
        if (data[nonceOff] != (byte) Protocol.DIR_CLIENT_TO_SERVER) {
            return null;
        }
        byte[] header = new byte[Protocol.UDP_HEADER];
        System.arraycopy(data, 0, header, 0, Protocol.UDP_HEADER);
        byte[] nonce = new byte[Protocol.NONCE_LEN];
        System.arraycopy(data, nonceOff, nonce, 0, Protocol.NONCE_LEN);
        int ctOff = Protocol.UDP_HEADER + Protocol.NONCE_LEN;
        byte[] pt = decrypt(key, nonce, header, data, ctOff, len - ctOff);
        if (pt == null) {
            return null;
        }
        return new Opened(data[1] & 0xFF, nonce, pt);
    }

    /** Ciphertext followed by the 16 byte tag. */
    public static byte[] encrypt(byte[] key, byte[] nonce, byte[] aad, byte[] plaintext) {
        try {
            Cipher c = Cipher.getInstance("ChaCha20-Poly1305");
            c.init(Cipher.ENCRYPT_MODE, new SecretKeySpec(key, "ChaCha20"), new IvParameterSpec(nonce));
            c.updateAAD(aad);
            return c.doFinal(plaintext);
        } catch (GeneralSecurityException e) {
            throw new IllegalStateException("ChaCha20-Poly1305 unavailable", e);
        }
    }

    /** Returns the plaintext, or null if authentication fails. */
    public static byte[] decrypt(byte[] key, byte[] nonce, byte[] aad, byte[] data, int off, int len) {
        try {
            Cipher c = Cipher.getInstance("ChaCha20-Poly1305");
            c.init(Cipher.DECRYPT_MODE, new SecretKeySpec(key, "ChaCha20"), new IvParameterSpec(nonce));
            c.updateAAD(aad);
            return c.doFinal(data, off, len);
        } catch (GeneralSecurityException | RuntimeException e) {
            return null;
        }
    }
}
