package dev.volt.voice.core;

import static org.junit.jupiter.api.Assertions.assertArrayEquals;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.net.DatagramPacket;
import java.net.DatagramSocket;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.util.Map;
import java.util.UUID;
import java.util.concurrent.atomic.AtomicInteger;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;

/** End to end over loopback sockets, calling the server's handler directly (no receive thread). */
class UdpServerTest {
    DatagramSocket serverSock;
    DatagramSocket aSock;
    DatagramSocket bSock;
    SessionRegistry reg;
    GroupManager groups;
    UdpServer server;
    Session a;
    Session b;
    final AtomicInteger firstContacts = new AtomicInteger();
    final UUID world = new UUID(5, 5);
    volatile int rate = 100;

    @BeforeEach
    void setUp() throws Exception {
        InetAddress lo = InetAddress.getLoopbackAddress();
        serverSock = new DatagramSocket(new InetSocketAddress(lo, 0));
        aSock = new DatagramSocket(new InetSocketAddress(lo, 0));
        bSock = new DatagramSocket(new InetSocketAddress(lo, 0));
        bSock.setSoTimeout(500);
        aSock.setSoTimeout(500);
        reg = new SessionRegistry();
        groups = new GroupManager(() -> new GroupManager.Settings(true, 10, 10, 32));
        a = reg.create(new UUID(0, 1), "A");
        b = reg.create(new UUID(0, 2), "B");
        Map<UUID, Relay.Loc> snap = Map.of(
                a.player, new Relay.Loc(world, 0, 0, 0),
                b.player, new Relay.Loc(world, 24, 0, 0));
        VoiceSettings vs = new VoiceSettings("t", "", 25565, 24454, "127.0.0.1", 0, 48, false, 0, true, 10, 10, 32, Map.of());
        server = new UdpServer(serverSock, reg, groups, () -> snap, () -> {
            return new VoiceSettings("t", "", 25565, 24454, "127.0.0.1", 0, 48, false, rate, true, 10, 10, 32, Map.of());
        }, s -> firstContacts.incrementAndGet(), 1);
        assertNotNull(vs);
    }

    @AfterEach
    void tearDown() {
        server.close();
        aSock.close();
        bSock.close();
    }

    long ctr = 0;

    void clientSend(Session s, DatagramSocket from, int type, byte[] pt) {
        byte[] pkt = UdpCrypto.seal(s.key, type, s.sessionId & 0xFFFFFFFFL,
                UdpCrypto.nonce(Protocol.DIR_CLIENT_TO_SERVER, ctr++), pt);
        server.handle(pkt, pkt.length, from.getLocalSocketAddress());
    }

    UdpCrypto.Opened clientReceive(Session s, DatagramSocket sock) throws Exception {
        byte[] buf = new byte[2048];
        DatagramPacket p = new DatagramPacket(buf, buf.length);
        sock.receive(p);
        byte[] header = new byte[6];
        System.arraycopy(buf, 0, header, 0, 6);
        byte[] nonce = new byte[12];
        System.arraycopy(buf, 6, nonce, 0, 12);
        assertEquals(Protocol.DIR_SERVER_TO_CLIENT, nonce[0]);
        byte[] pt = UdpCrypto.decrypt(s.key, nonce, header, buf, 18, p.getLength() - 18);
        assertNotNull(pt);
        return new UdpCrypto.Opened(buf[1] & 0xFF, nonce, pt);
    }

    byte[] audio(int codec, long seq, byte[] frame) {
        return new Wire.Writer().u8(codec).u32(seq).bytes(frame).toByteArray();
    }

    @Test
    void pingGetsPongAndActivatesOnce() throws Exception {
        byte[] ts = new Wire.Writer().u64(123456789L).toByteArray();
        clientSend(a, aSock, Protocol.UDP_PING, ts);
        UdpCrypto.Opened pong = clientReceive(a, aSock);
        assertEquals(Protocol.UDP_PONG, pong.type());
        assertArrayEquals(ts, pong.plaintext());
        clientSend(a, aSock, Protocol.UDP_PING, ts);
        clientReceive(a, aSock);
        assertEquals(1, firstContacts.get());
        assertTrue(a.isActive());
    }

    @Test
    void audioIsRelayedWithGainAndSenderAndReencrypted() throws Exception {
        clientSend(a, aSock, Protocol.UDP_PING, new byte[8]);
        clientReceive(a, aSock);
        clientSend(b, bSock, Protocol.UDP_PING, new byte[8]);
        clientReceive(b, bSock);

        byte[] frame = {1, 2, 3, 4, 5, 6, 7};
        clientSend(a, aSock, Protocol.UDP_AUDIO_UP, audio(1, 77, frame));
        UdpCrypto.Opened got = clientReceive(b, bSock);
        assertEquals(Protocol.UDP_AUDIO_DOWN, got.type());
        Wire.Reader r = new Wire.Reader(got.plaintext());
        assertEquals(a.player, r.uuid());
        assertEquals(1, r.u8());
        assertEquals(77, r.u32());
        assertEquals(90, r.u8()); // 24 of 48 blocks
        assertEquals(Protocol.MODE_NEARBY, r.u8());
        assertArrayEquals(frame, r.rest());
    }

    @Test
    void mutedSenderAndVoiceOffRecipientGetNothing() throws Exception {
        clientSend(a, aSock, Protocol.UDP_PING, new byte[8]);
        clientReceive(a, aSock);
        clientSend(b, bSock, Protocol.UDP_PING, new byte[8]);
        clientReceive(b, bSock);

        a.flags(Protocol.FLAG_MUTED);
        clientSend(a, aSock, Protocol.UDP_AUDIO_UP, audio(1, 1, new byte[3]));
        a.flags(0);
        b.flags(Protocol.FLAG_VOICE_OFF);
        clientSend(a, aSock, Protocol.UDP_AUDIO_UP, audio(1, 2, new byte[3]));
        assertNull(tryReceive(bSock));
    }

    @Test
    void wrongKeyIsDroppedAndDoesNotMoveTheAddress() throws Exception {
        clientSend(a, aSock, Protocol.UDP_PING, new byte[8]);
        clientReceive(a, aSock);
        byte[] badKey = new byte[32];
        byte[] pkt = UdpCrypto.seal(badKey, Protocol.UDP_PING, a.sessionId & 0xFFFFFFFFL,
                UdpCrypto.nonce(Protocol.DIR_CLIENT_TO_SERVER, 999), new byte[8]);
        server.handle(pkt, pkt.length, bSock.getLocalSocketAddress());
        assertEquals(aSock.getLocalSocketAddress(), a.address());
        assertNull(tryReceive(bSock));
    }

    @Test
    void rateLimitDropsExcess() throws Exception {
        rate = 3;
        for (int i = 0; i < 6; i++) {
            clientSend(a, aSock, Protocol.UDP_PING, new byte[8]);
        }
        int pongs = 0;
        while (tryReceive(aSock) != null) {
            pongs++;
        }
        assertEquals(3, pongs);
    }

    @Test
    void oversizedPacketsAreIgnoredByReceiveLoop() throws Exception {
        // handled in the receive loop (len > 1200); here just check the constant the loop uses
        assertEquals(1200, Protocol.MAX_PACKET);
    }

    byte[] tryReceive(DatagramSocket s) {
        try {
            byte[] buf = new byte[2048];
            DatagramPacket p = new DatagramPacket(buf, buf.length);
            s.setSoTimeout(100);
            s.receive(p);
            return java.util.Arrays.copyOf(buf, p.getLength());
        } catch (java.net.SocketTimeoutException e) {
            return null;
        } catch (java.io.IOException e) {
            throw new RuntimeException(e);
        }
    }
}
