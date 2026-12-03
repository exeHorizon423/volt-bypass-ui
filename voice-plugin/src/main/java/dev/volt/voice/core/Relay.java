package dev.volt.voice.core;

import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.UUID;

/** Decides who hears an AUDIO packet. Pure; no I/O. */
public final class Relay {
    private Relay() {}

    /** Player position as the main thread last saw it. */
    public record Loc(UUID world, double x, double y, double z) {}

    public record Target(UUID player, int gain, int mode) {}

    /** What the relay needs to know about potential recipients. */
    public interface Directory {
        /** Flags of a player who is known to the voice system (has a session and is active), or -1. */
        int flagsOf(UUID player);
    }

    /**
     * @param groupMembers the sender's group (including the sender) or empty
     * @param snapshot     locations refreshed on the main thread
     */
    public static List<Target> plan(
            UUID sender,
            List<UUID> groupMembers,
            Map<UUID, Loc> snapshot,
            Directory dir,
            double range,
            boolean groupAlsoProximity) {
        List<Target> out = new ArrayList<>();
        Set<UUID> inGroup = new HashSet<>(groupMembers);
        for (UUID m : groupMembers) {
            if (m.equals(sender) || !canHear(dir, m)) {
                continue;
            }
            out.add(new Target(m, 255, Protocol.MODE_GROUP));
        }
        if (!groupMembers.isEmpty() && !groupAlsoProximity) {
            return out;
        }
        Loc me = snapshot.get(sender);
        if (me == null) {
            return out;
        }
        for (Map.Entry<UUID, Loc> e : snapshot.entrySet()) {
            UUID id = e.getKey();
            if (id.equals(sender) || inGroup.contains(id) || !canHear(dir, id)) {
                continue;
            }
            Loc l = e.getValue();
            if (!l.world().equals(me.world())) {
                continue;
            }
            double dx = l.x() - me.x();
            double dy = l.y() - me.y();
            double dz = l.z() - me.z();
            double dist = Math.sqrt(dx * dx + dy * dy + dz * dz);
            if (dist > range) {
                continue;
            }
            out.add(new Target(id, Gain.forDistance(dist, range), Protocol.MODE_NEARBY));
        }
        return out;
    }

    private static boolean canHear(Directory dir, UUID id) {
        int f = dir.flagsOf(id);
        return f >= 0 && (f & Protocol.FLAG_VOICE_OFF) == 0;
    }
}
