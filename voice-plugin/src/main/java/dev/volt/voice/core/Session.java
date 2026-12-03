package dev.volt.voice.core;

import java.net.InetSocketAddress;
import java.util.UUID;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.concurrent.atomic.AtomicLong;

/** One player's voice session. Fields written from several threads are volatile or atomic. */
public final class Session {
    public final UUID player;
    public final String name;
    public final int sessionId;
    public final byte[] key;

    private final AtomicLong serverCounter = new AtomicLong();
    private final AtomicBoolean active = new AtomicBoolean();
    private volatile InetSocketAddress address;
    private volatile int flags;

    // Rate limiting window (guarded by the instance lock).
    private long windowStartNanos;
    private int windowCount;

    public Session(UUID player, String name, int sessionId, byte[] key) {
        this.player = player;
        this.name = name;
        this.sessionId = sessionId;
        this.key = key;
    }

    /** Next server-to-client nonce. */
    public byte[] nextNonce() {
        return UdpCrypto.nonce(Protocol.DIR_SERVER_TO_CLIENT, serverCounter.getAndIncrement());
    }

    /** True exactly once: the call that makes this session "known" (appears in flag lists). */
    public boolean activate() {
        return active.compareAndSet(false, true);
    }

    public boolean isActive() {
        return active.get();
    }

    public InetSocketAddress address() {
        return address;
    }

    public void address(InetSocketAddress a) {
        this.address = a;
    }

    public int flags() {
        return flags;
    }

    public void flags(int f) {
        this.flags = f & Protocol.FLAG_MASK;
    }

    /** Fixed one-second window. Returns false if this packet exceeds {@code perSecond}. */
    public synchronized boolean allowPacket(int perSecond, long nowNanos) {
        if (nowNanos - windowStartNanos >= 1_000_000_000L) {
            windowStartNanos = nowNanos;
            windowCount = 0;
        }
        return ++windowCount <= perSecond;
    }
}
