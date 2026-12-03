package dev.volt.voice.core;

import java.security.SecureRandom;
import java.util.Collection;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;

/** Live sessions by player and by session id. Thread-safe. */
public final class SessionRegistry {
    private final ConcurrentHashMap<UUID, Session> byPlayer = new ConcurrentHashMap<>();
    private final ConcurrentHashMap<Integer, Session> byId = new ConcurrentHashMap<>();
    private final SecureRandom random;

    public SessionRegistry() {
        this(new SecureRandom());
    }

    public SessionRegistry(SecureRandom random) {
        this.random = random;
    }

    /** Creates a session with a fresh key and an id unique among live sessions, replacing any old one. */
    public synchronized Session create(UUID player, String name) {
        remove(player);
        byte[] key = new byte[32];
        random.nextBytes(key);
        int id;
        do {
            id = random.nextInt();
        } while (byId.containsKey(id));
        Session s = new Session(player, name, id, key);
        byPlayer.put(player, s);
        byId.put(id, s);
        return s;
    }

    public synchronized Session remove(UUID player) {
        Session s = byPlayer.remove(player);
        if (s != null) {
            byId.remove(s.sessionId, s);
        }
        return s;
    }

    public Session byPlayer(UUID player) {
        return byPlayer.get(player);
    }

    public Session byId(int sessionId) {
        return byId.get(sessionId);
    }

    public Collection<Session> all() {
        return byPlayer.values();
    }

    public int count() {
        return byPlayer.size();
    }
}
