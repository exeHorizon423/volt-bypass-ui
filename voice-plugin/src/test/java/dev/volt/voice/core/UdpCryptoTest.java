package dev.volt.voice.core;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;

import java.nio.charset.StandardCharsets;
import java.util.HexFormat;
import org.junit.jupiter.api.Test;

class UdpCryptoTest {
    static byte[] key0to31() {
        byte[] k = new byte[32];
        for (int i = 0; i < 32; i++) {
            k[i] = (byte) i;
        }
        return k;
    }

    /** Golden value for the Rust side: key 0..31, nonce 00..00 01, aad 01 01 00 00 00 05, "volt". */
    static final String GOLDEN_CIPHERTEXT_AND_TAG = "1f3310adcc808552129af0f5280bd7c3d386894a";

    @Test
    void goldenVector() {
        byte[] nonce = new byte[12];
        nonce[11] = 1;
        byte[] aad = {1, 1, 0, 0, 0, 5};
        byte[] out = UdpCrypto.encrypt(key0to31(), nonce, aad, "volt".getBytes(StandardCharsets.US_ASCII));
        String hex = HexFormat.of().formatHex(out);
        System.out.println("GOLDEN ciphertext+tag = " + hex);
        assertEquals(GOLDEN_CIPHERTEXT_AND_TAG, hex);
        byte[] back = UdpCrypto.decrypt(key0to31(), nonce, aad, out, 0, out.length);
        assertArrayEquals("volt".getBytes(StandardCharsets.US_ASCII), back);
    }

    @Test
    void nonceLayout() {
        byte[] n = UdpCrypto.nonce(Protocol.DIR_SERVER_TO_CLIENT, 0x0102030405060708L);
        assertArrayEquals(new byte[] {1, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8}, n);
        assertEquals(0, UdpCrypto.nonce(Protocol.DIR_CLIENT_TO_SERVER, 7)[0]);
    }

    @Test
    void sealOpenRoundTrip() {
        byte[] key = key0to31();
        long sid = 0xDEADBEEFL;
        byte[] pt = {9, 8, 7, 6, 5};
        byte[] pkt = UdpCrypto.seal(key, Protocol.UDP_AUDIO_UP, sid, UdpCrypto.nonce(Protocol.DIR_CLIENT_TO_SERVER, 42), pt);
        assertEquals(6 + 12 + pt.length + 16, pkt.length);
        assertEquals(1, pkt[0]);
        assertEquals(Protocol.UDP_AUDIO_UP, pkt[1]);
        assertEquals(sid, UdpCrypto.peekSessionId(pkt, pkt.length));
        UdpCrypto.Opened o = UdpCrypto.openFromClient(key, pkt, pkt.length);
        assertNotNull(o);
        assertEquals(Protocol.UDP_AUDIO_UP, o.type());
        assertArrayEquals(pt, o.plaintext());
    }

    @Test
    void tamperedWrongKeyAndWrongDirectionAreRejected() {
        byte[] key = key0to31();
        byte[] pkt = UdpCrypto.seal(key, Protocol.UDP_PING, 5, UdpCrypto.nonce(Protocol.DIR_CLIENT_TO_SERVER, 1), new byte[8]);

        byte[] flippedBody = pkt.clone();
        flippedBody[flippedBody.length - 1] ^= 1;
        assertNull(UdpCrypto.openFromClient(key, flippedBody, flippedBody.length));

        // the type byte is part of the AAD
        byte[] flippedType = pkt.clone();
        flippedType[1] = Protocol.UDP_AUDIO_UP;
        assertNull(UdpCrypto.openFromClient(key, flippedType, flippedType.length));

        byte[] otherKey = key.clone();
        otherKey[0] ^= 0x55;
        assertNull(UdpCrypto.openFromClient(otherKey, pkt, pkt.length));

        byte[] serverDir = UdpCrypto.seal(key, Protocol.UDP_PING, 5, UdpCrypto.nonce(Protocol.DIR_SERVER_TO_CLIENT, 1), new byte[8]);
        assertNull(UdpCrypto.openFromClient(key, serverDir, serverDir.length));

        assertNull(UdpCrypto.openFromClient(key, pkt, 20)); // truncated
    }

    @Test
    void peekRejectsWrongVersionAndShortPackets() {
        byte[] pkt = UdpCrypto.seal(key0to31(), 1, 1, UdpCrypto.nonce(0, 0), new byte[8]);
        pkt[0] = 2;
        assertEquals(-1, UdpCrypto.peekSessionId(pkt, pkt.length));
        assertEquals(-1, UdpCrypto.peekSessionId(new byte[10], 10));
    }
}
