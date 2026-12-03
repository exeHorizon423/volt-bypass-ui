package dev.volt.voice.core;

import java.net.DatagramPacket;
import java.net.DatagramSocket;
import java.net.InetSocketAddress;
import java.net.SocketAddress;
import java.util.Arrays;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.concurrent.ArrayBlockingQueue;
import java.util.concurrent.RejectedExecutionException;
import java.util.concurrent.ThreadFactory;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.function.Consumer;
import java.util.function.Supplier;

/**
 * The UDP half: one receive thread, a small bounded worker pool. Nothing here touches
 * Bukkit; player positions come from a snapshot maintained by the main thread.
 * Every failure is a silent drop.
 */
public final class UdpServer implements AutoCloseable {
    private final DatagramSocket socket;
    private final SessionRegistry sessions;
    private final GroupManager groups;
    private final Supplier<Map<UUID, Relay.Loc>> snapshot;
    private final Supplier<VoiceSettings> settings;
    private final Consumer<Session> onFirstContact;
    private final ThreadPoolExecutor workers;
    private final Thread receiver;
    private volatile boolean running = true;

    public UdpServer(
            DatagramSocket socket,
            SessionRegistry sessions,
            GroupManager groups,
            Supplier<Map<UUID, Relay.Loc>> snapshot,
            Supplier<VoiceSettings> settings,
            Consumer<Session> onFirstContact,
            int workerThreads) {
        this.socket = socket;
        this.sessions = sessions;
        this.groups = groups;
        this.snapshot = snapshot;
        this.settings = settings;
        this.onFirstContact = onFirstContact;
        ThreadFactory tf = new ThreadFactory() {
            private int n;

            @Override
            public synchronized Thread newThread(Runnable r) {
                Thread t = new Thread(r, "VoltVoice-udp-worker-" + (++n));
                t.setDaemon(true);
                return t;
            }
        };
        this.workers = new ThreadPoolExecutor(
                workerThreads,
                workerThreads,
                30,
                TimeUnit.SECONDS,
                new ArrayBlockingQueue<>(2048),
                tf,
                new ThreadPoolExecutor.DiscardPolicy());
        this.receiver = new Thread(this::receiveLoop, "VoltVoice-udp-receive");
        this.receiver.setDaemon(true);
    }

    public void start() {
        receiver.start();
    }

    private void receiveLoop() {
        byte[] buf = new byte[2048];
        DatagramPacket p = new DatagramPacket(buf, buf.length);
        while (running) {
            try {
                p.setLength(buf.length);
                socket.receive(p);
                int len = p.getLength();
                // Cheap rejects on the receive thread, before anything is queued.
                if (len > Protocol.MAX_PACKET
                        || len < Protocol.UDP_HEADER + Protocol.NONCE_LEN + Protocol.TAG_LEN) {
                    continue;
                }
                byte[] copy = Arrays.copyOf(buf, len);
                SocketAddress src = p.getSocketAddress();
                workers.execute(() -> handleSafely(copy, len, src));
            } catch (RejectedExecutionException e) {
                // queue full: drop
            } catch (Exception e) {
                if (!running || socket.isClosed()) {
                    return;
                }
                // anything else: drop and keep listening
            }
        }
    }

    private void handleSafely(byte[] data, int len, SocketAddress src) {
        try {
            handle(data, len, src);
        } catch (Throwable t) {
            // silent drop
        }
    }

    /** Package-visible for tests: processes one datagram synchronously. */
    void handle(byte[] data, int len, SocketAddress src) {
        if (!(src instanceof InetSocketAddress from)) {
            return;
        }
        long sid = UdpCrypto.peekSessionId(data, len);
        if (sid < 0) {
            return;
        }
        Session session = sessions.byId((int) sid);
        if (session == null) {
            return;
        }
        VoiceSettings cfg = settings.get();
        UdpCrypto.Opened opened = UdpCrypto.openFromClient(session.key, data, len);
        if (opened == null) {
            return;
        }
        // Rate limit only authenticated packets, so a forged packet carrying someone's
        // session id cannot use up that player's allowance.
        if (!session.allowPacket(cfg.maxPacketRate(), System.nanoTime())) {
            return;
        }
        session.address(from);
        switch (opened.type()) {
            case Protocol.UDP_PING -> onPing(session, opened.plaintext());
            case Protocol.UDP_AUDIO_UP -> onAudio(session, opened.plaintext(), cfg);
            default -> {
            }
        }
    }

    private void onPing(Session session, byte[] plaintext) {
        if (plaintext.length < 8) {
            return;
        }
        byte[] echo = Arrays.copyOf(plaintext, 8);
        send(session, Protocol.UDP_PONG, echo);
        if (session.activate()) {
            onFirstContact.accept(session);
        }
    }

    private void onAudio(Session sender, byte[] pt, VoiceSettings cfg) {
        // u8 codec, u32 seq, frame bytes
        if (pt.length < 5) {
            return;
        }
        if ((sender.flags() & Protocol.FLAG_MUTED) != 0) {
            return;
        }
        List<UUID> members = groups.membersOf(sender.player);
        List<Relay.Target> targets = Relay.plan(
                sender.player,
                members,
                snapshot.get(),
                id -> {
                    Session s = sessions.byPlayer(id);
                    return s != null && s.isActive() ? s.flags() : -1;
                },
                cfg.range(),
                cfg.groupAlsoProximity());
        for (Relay.Target t : targets) {
            Session rs = sessions.byPlayer(t.player());
            if (rs == null || rs.address() == null) {
                continue;
            }
            Wire.Writer w = new Wire.Writer()
                    .uuid(sender.player)
                    .u8(pt[0] & 0xFF)
                    .bytes(pt, 1, 4)
                    .u8(t.gain())
                    .u8(t.mode())
                    .bytes(pt, 5, pt.length - 5);
            send(rs, Protocol.UDP_AUDIO_DOWN, w.toByteArray());
        }
    }

    private void send(Session to, int type, byte[] plaintext) {
        InetSocketAddress addr = to.address();
        if (addr == null) {
            return;
        }
        try {
            byte[] pkt = UdpCrypto.seal(to.key, type, to.sessionId & 0xFFFFFFFFL, to.nextNonce(), plaintext);
            socket.send(new DatagramPacket(pkt, pkt.length, addr));
        } catch (Exception e) {
            // silent drop
        }
    }

    @Override
    public void close() {
        running = false;
        socket.close();
        workers.shutdownNow();
    }
}
