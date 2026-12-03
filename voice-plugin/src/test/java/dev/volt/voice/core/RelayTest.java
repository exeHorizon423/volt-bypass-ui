package dev.volt.voice.core;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import org.junit.jupiter.api.Test;

class RelayTest {
    final UUID w1 = new UUID(100, 1);
    final UUID w2 = new UUID(100, 2);
    final UUID p = new UUID(0, 1);
    final UUID q = new UUID(0, 2);
    final UUID r = new UUID(0, 3);
    final UUID s = new UUID(0, 4);

    final Map<UUID, Relay.Loc> snap = new HashMap<>();
    final Map<UUID, Integer> flags = new HashMap<>();

    void online(UUID id, UUID world, double x, double y, double z, int f) {
        snap.put(id, new Relay.Loc(world, x, y, z));
        flags.put(id, f);
    }

    List<Relay.Target> plan(UUID sender, List<UUID> group, boolean also) {
        return Relay.plan(sender, group, snap, id -> flags.getOrDefault(id, -1), 48, also);
    }

    Relay.Target find(List<Relay.Target> l, UUID id) {
        return l.stream().filter(t -> t.player().equals(id)).findFirst().orElse(null);
    }

    @Test
    void proximityRespectsRangeAndWorld() {
        online(p, w1, 0, 64, 0, 0);
        online(q, w1, 24, 64, 0, 0); // 24 away
        online(r, w1, 49, 64, 0, 0); // out of range
        online(s, w2, 1, 64, 0, 0); // other world
        List<Relay.Target> t = plan(p, List.of(), false);
        assertEquals(1, t.size());
        assertEquals(q, t.get(0).player());
        assertEquals(Protocol.MODE_NEARBY, t.get(0).mode());
        assertEquals(90, t.get(0).gain());
    }

    @Test
    void distanceIsThreeDimensionalAndInclusiveAtRange() {
        online(p, w1, 0, 0, 0, 0);
        online(q, w1, 0, 48, 0, 0);
        online(r, w1, 30, 40, 0, 0); // 50 > 48
        List<Relay.Target> t = plan(p, List.of(), false);
        assertEquals(1, t.size());
        assertEquals(q, t.get(0).player());
        assertEquals(8, t.get(0).gain());
    }

    @Test
    void neverToSelfOrVoiceOffOrUnknownPlayers() {
        online(p, w1, 0, 0, 0, 0);
        online(q, w1, 1, 0, 0, Protocol.FLAG_VOICE_OFF);
        online(r, w1, 1, 0, 0, Protocol.FLAG_MUTED); // muted players still listen
        snap.put(s, new Relay.Loc(w1, 1, 0, 0)); // online but no active voice session
        List<Relay.Target> t = plan(p, List.of(), false);
        assertEquals(1, t.size());
        assertEquals(r, t.get(0).player());
    }

    @Test
    void groupMembersHearFullGainAnywhereAndOthersDoNot() {
        online(p, w1, 0, 0, 0, 0);
        online(q, w2, 5000, 0, 0, 0); // group member, other world and far
        online(r, w1, 1, 0, 0, 0); // right next to p, not in group
        List<Relay.Target> t = plan(p, List.of(p, q), false);
        assertEquals(1, t.size());
        assertEquals(q, t.get(0).player());
        assertEquals(255, t.get(0).gain());
        assertEquals(Protocol.MODE_GROUP, t.get(0).mode());
    }

    @Test
    void groupAlsoProximityAddsNearbyNonMembersOnce() {
        online(p, w1, 0, 0, 0, 0);
        online(q, w1, 10, 0, 0, 0); // member, also near: group mode only
        online(r, w1, 24, 0, 0, 0); // non member near
        online(s, w1, 100, 0, 0, 0); // far
        List<Relay.Target> t = plan(p, List.of(p, q), true);
        assertEquals(2, t.size());
        assertEquals(Protocol.MODE_GROUP, find(t, q).mode());
        assertEquals(255, find(t, q).gain());
        assertEquals(Protocol.MODE_NEARBY, find(t, r).mode());
        assertEquals(90, find(t, r).gain());
        assertTrue(find(t, s) == null);
    }

    @Test
    void voiceOffGroupMemberIsSkipped() {
        online(p, w1, 0, 0, 0, 0);
        online(q, w1, 0, 0, 0, Protocol.FLAG_VOICE_OFF);
        assertTrue(plan(p, List.of(p, q), false).isEmpty());
    }

    @Test
    void senderWithoutLocationOnlyReachesGroup() {
        online(q, w1, 0, 0, 0, 0);
        flags.put(p, 0);
        assertTrue(plan(p, List.of(), false).isEmpty());
        assertEquals(1, plan(p, List.of(p, q), true).size());
    }
}
