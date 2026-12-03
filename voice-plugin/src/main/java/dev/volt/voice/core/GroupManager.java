package dev.volt.voice.core;

import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.UUID;
import java.util.function.Supplier;

/**
 * Voice groups. Pure logic, thread-safe (every method is synchronized; the UDP threads
 * only call {@link #membersOf}, which copies).
 */
public final class GroupManager {
    public record Settings(boolean enabled, int maxGroups, int maxGroupSize, int maxNameLength) {}

    public enum Error {
        DISABLED,
        INVALID_NAME,
        NAME_TOO_LONG,
        PASSWORD_TOO_LONG,
        EXISTS,
        TOO_MANY_GROUPS,
        NOT_FOUND,
        WRONG_PASSWORD,
        FULL
    }

    /**
     * Outcome of an operation. {@code error} is null on success. {@code toNotify} lists every
     * player whose group state changed (or who asked and should see the result); the caller
     * sends each one a GROUP_STATE built from {@link #viewOf}.
     */
    public record Result(Error error, List<UUID> toNotify) {
        public boolean ok() {
            return error == null;
        }
    }

    /** Immutable snapshot of one group. */
    public record View(String name, boolean hasPassword, List<UUID> members) {}

    public static final int MAX_PASSWORD_LENGTH = 32;

    private static final class Group {
        final String name;
        final byte[] password; // empty = none
        final LinkedHashSet<UUID> members = new LinkedHashSet<>();

        Group(String name, byte[] password) {
            this.name = name;
            this.password = password;
        }
    }

    private final Supplier<Settings> settings;
    private final Map<String, Group> byKey = new HashMap<>();
    private final Map<UUID, Group> ofPlayer = new HashMap<>();

    public GroupManager(Supplier<Settings> settings) {
        this.settings = settings;
    }

    private static String key(String name) {
        return name.toLowerCase(Locale.ROOT);
    }

    private static boolean badChars(String s) {
        for (int i = 0; i < s.length(); i++) {
            if (Character.isISOControl(s.charAt(i))) {
                return true;
            }
        }
        return false;
    }

    private static Result fail(Error e) {
        return new Result(e, List.of());
    }

    /** Validates name and password; returns an error or null. */
    private Error validate(Settings s, String name, String password) {
        if (name.isEmpty() || badChars(name)) {
            return Error.INVALID_NAME;
        }
        int limit = Math.min(Protocol.MAX_NAME_CHARS, s.maxNameLength());
        if (name.codePointCount(0, name.length()) > limit || Wire.utf8Length(name) > Wire.MAX_STRING_BYTES) {
            return Error.NAME_TOO_LONG;
        }
        if (password.codePointCount(0, password.length()) > MAX_PASSWORD_LENGTH || badChars(password)) {
            return Error.PASSWORD_TOO_LONG;
        }
        return null;
    }

    public synchronized Result create(UUID player, String rawName, String password) {
        Settings s = settings.get();
        if (!s.enabled()) {
            return fail(Error.DISABLED);
        }
        String name = rawName.strip();
        Error bad = validate(s, name, password);
        if (bad != null) {
            return fail(bad);
        }
        if (byKey.containsKey(key(name))) {
            return fail(Error.EXISTS);
        }
        // The group the player leaves does not count against the limit if it disappears.
        Group current = ofPlayer.get(player);
        int groupsAfterLeave = byKey.size() - (current != null && current.members.size() == 1 ? 1 : 0);
        if (groupsAfterLeave >= s.maxGroups()) {
            return fail(Error.TOO_MANY_GROUPS);
        }
        List<UUID> notify = new ArrayList<>();
        notify.add(player);
        removeFromCurrent(player, notify);
        Group g = new Group(name, password.getBytes(StandardCharsets.UTF_8));
        g.members.add(player);
        byKey.put(key(name), g);
        ofPlayer.put(player, g);
        return new Result(null, dedupe(notify));
    }

    public synchronized Result join(UUID player, String rawName, String password) {
        Settings s = settings.get();
        if (!s.enabled()) {
            return fail(Error.DISABLED);
        }
        String name = rawName.strip();
        if (name.isEmpty() || badChars(name)) {
            return fail(Error.INVALID_NAME);
        }
        Group g = byKey.get(key(name));
        if (g == null) {
            return fail(Error.NOT_FOUND);
        }
        if (g.members.contains(player)) {
            return new Result(null, List.of(player)); // already in: just resend the state
        }
        if (g.password.length > 0
                && !MessageDigest.isEqual(g.password, password.getBytes(StandardCharsets.UTF_8))) {
            return fail(Error.WRONG_PASSWORD);
        }
        if (g.members.size() >= Math.min(255, s.maxGroupSize())) {
            return fail(Error.FULL);
        }
        List<UUID> notify = new ArrayList<>();
        removeFromCurrent(player, notify);
        g.members.add(player);
        ofPlayer.put(player, g);
        notify.addAll(g.members);
        return new Result(null, dedupe(notify));
    }

    /** Leave (or disconnect). Notifies the player and whoever stays behind. */
    public synchronized Result leave(UUID player) {
        List<UUID> notify = new ArrayList<>();
        notify.add(player);
        removeFromCurrent(player, notify);
        return new Result(null, dedupe(notify));
    }

    /** Disconnect: like leave, but the departed player is not in the notify list. */
    public synchronized List<UUID> remove(UUID player) {
        List<UUID> notify = new ArrayList<>();
        removeFromCurrent(player, notify);
        return dedupe(notify);
    }

    private void removeFromCurrent(UUID player, List<UUID> notifyRemaining) {
        Group g = ofPlayer.remove(player);
        if (g == null) {
            return;
        }
        g.members.remove(player);
        if (g.members.isEmpty()) {
            byKey.remove(key(g.name));
        } else {
            notifyRemaining.addAll(g.members);
        }
    }

    private static List<UUID> dedupe(List<UUID> in) {
        return new ArrayList<>(new LinkedHashSet<>(in));
    }

    /** The group of {@code player}, or null. */
    public synchronized View viewOf(UUID player) {
        Group g = ofPlayer.get(player);
        return g == null ? null : view(g);
    }

    private static View view(Group g) {
        return new View(g.name, g.password.length > 0, List.copyOf(g.members));
    }

    /** Members of the player's group including the player, or an empty list. */
    public synchronized List<UUID> membersOf(UUID player) {
        Group g = ofPlayer.get(player);
        return g == null ? List.of() : List.copyOf(g.members);
    }

    public synchronized List<ControlCodec.GroupSummary> list() {
        List<ControlCodec.GroupSummary> out = new ArrayList<>(byKey.size());
        for (Group g : byKey.values()) {
            out.add(new ControlCodec.GroupSummary(g.name, g.password.length > 0, g.members.size()));
        }
        out.sort((a, b) -> a.name().compareToIgnoreCase(b.name()));
        return Collections.unmodifiableList(out);
    }

    public synchronized int count() {
        return byKey.size();
    }

    public synchronized Set<UUID> allMembers() {
        return Set.copyOf(ofPlayer.keySet());
    }
}
