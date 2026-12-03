package dev.volt.voice.core;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.List;
import java.util.Set;
import java.util.UUID;
import org.junit.jupiter.api.Test;

class GroupManagerTest {
    final UUID a = new UUID(0, 1);
    final UUID b = new UUID(0, 2);
    final UUID c = new UUID(0, 3);

    GroupManager mgr(boolean enabled, int maxGroups, int maxSize) {
        return new GroupManager(() -> new GroupManager.Settings(enabled, maxGroups, maxSize, 32));
    }

    @Test
    void createJoinLeaveDeletesWhenEmpty() {
        GroupManager g = mgr(true, 50, 32);
        GroupManager.Result r = g.create(a, "Team", "");
        assertTrue(r.ok());
        assertEquals(List.of(a), r.toNotify());
        assertEquals(1, g.count());

        r = g.join(b, "team", ""); // case-insensitive
        assertTrue(r.ok());
        assertEquals(Set.of(a, b), Set.copyOf(r.toNotify()));
        assertEquals(List.of(a, b), g.viewOf(b).members());
        assertEquals("Team", g.viewOf(b).name());

        r = g.leave(a);
        assertEquals(Set.of(a, b), Set.copyOf(r.toNotify())); // leaver sees "no group", b sees update
        assertNull(g.viewOf(a));
        assertEquals(List.of(b), g.viewOf(b).members());

        g.leave(b);
        assertEquals(0, g.count());
        assertEquals(GroupManager.Error.NOT_FOUND, g.join(c, "Team", "").error());
    }

    @Test
    void namesAreUniqueCaseInsensitive() {
        GroupManager g = mgr(true, 50, 32);
        assertTrue(g.create(a, "Alpha", "").ok());
        assertEquals(GroupManager.Error.EXISTS, g.create(b, "ALPHA", "").error());
        assertEquals(GroupManager.Error.EXISTS, g.create(b, "  alpha ", "").error());
    }

    @Test
    void passwords() {
        GroupManager g = mgr(true, 50, 32);
        g.create(a, "Secret", "hunter2");
        assertTrue(g.viewOf(a).hasPassword());
        assertEquals(GroupManager.Error.WRONG_PASSWORD, g.join(b, "Secret", "nope").error());
        assertEquals(GroupManager.Error.WRONG_PASSWORD, g.join(b, "Secret", "").error());
        assertTrue(g.join(b, "Secret", "hunter2").ok());
        g.create(c, "Open", "");
        assertFalse(g.viewOf(c).hasPassword());
    }

    @Test
    void limits() {
        GroupManager g = mgr(true, 2, 2);
        assertTrue(g.create(a, "G1", "").ok());
        assertTrue(g.create(b, "G2", "").ok());
        assertEquals(GroupManager.Error.TOO_MANY_GROUPS, g.create(c, "G3", "").error());
        // a is alone in G1: creating another moves a, so the count does not grow
        assertTrue(g.create(a, "G1b", "").ok());
        assertEquals(2, g.count());

        assertTrue(g.join(c, "G2", "").ok());
        GroupManager.Result full = g.join(a, "G2", "");
        assertEquals(GroupManager.Error.FULL, full.error());
        assertEquals("G1b", g.viewOf(a).name()); // failed join leaves a where they were
    }

    @Test
    void nameAndPasswordLengths() {
        GroupManager g = mgr(true, 50, 32);
        assertEquals(GroupManager.Error.INVALID_NAME, g.create(a, "   ", "").error());
        assertEquals(GroupManager.Error.INVALID_NAME, g.create(a, "bad\nname", "").error());
        assertEquals(GroupManager.Error.NAME_TOO_LONG, g.create(a, "x".repeat(33), "").error());
        assertTrue(g.create(a, "x".repeat(32), "").ok());
        assertEquals(GroupManager.Error.PASSWORD_TOO_LONG, g.create(b, "ok", "p".repeat(33)).error());
        assertTrue(g.create(b, "ok", "p".repeat(32)).ok());
        // 32 characters but more than 64 bytes
        assertEquals(GroupManager.Error.NAME_TOO_LONG, g.create(c, "€".repeat(32), "").error());
    }

    @Test
    void configuredNameLimit() {
        GroupManager g = new GroupManager(() -> new GroupManager.Settings(true, 5, 5, 10));
        assertEquals(GroupManager.Error.NAME_TOO_LONG, g.create(a, "12345678901", "").error());
        assertTrue(g.create(a, "1234567890", "").ok());
    }

    @Test
    void disabled() {
        GroupManager g = mgr(false, 50, 32);
        assertEquals(GroupManager.Error.DISABLED, g.create(a, "X", "").error());
        assertEquals(GroupManager.Error.DISABLED, g.join(a, "X", "").error());
    }

    @Test
    void creatingOrJoiningMovesYouOutOfTheOldGroup() {
        GroupManager g = mgr(true, 50, 32);
        g.create(a, "One", "");
        g.join(b, "One", "");
        GroupManager.Result r = g.create(a, "Two", "");
        assertTrue(r.ok());
        assertEquals(Set.of(a, b), Set.copyOf(r.toNotify()));
        assertEquals(List.of(b), g.viewOf(b).members());
        assertEquals(List.of(a), g.viewOf(a).members());
    }

    @Test
    void disconnectRemovesAndNotifiesRemaining() {
        GroupManager g = mgr(true, 50, 32);
        g.create(a, "One", "");
        g.join(b, "One", "");
        assertEquals(List.of(b), g.remove(a));
        assertEquals(List.of(), g.remove(b));
        assertEquals(0, g.count());
        assertEquals(List.of(), g.remove(c));
    }

    @Test
    void listAndMembersOf() {
        GroupManager g = mgr(true, 50, 32);
        g.create(a, "beta", "x");
        g.create(b, "Alpha", "");
        g.join(c, "Alpha", "");
        List<ControlCodec.GroupSummary> l = g.list();
        assertEquals("Alpha", l.get(0).name());
        assertEquals(2, l.get(0).members());
        assertFalse(l.get(0).hasPassword());
        assertTrue(l.get(1).hasPassword());
        assertEquals(List.of(b, c), g.membersOf(c));
        assertEquals(List.of(), g.membersOf(new UUID(7, 7)));
    }
}
