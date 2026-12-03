package dev.volt.voice.plugin;

import dev.volt.voice.core.Protocol;
import dev.volt.voice.core.VoiceSettings;
import java.net.InetAddress;
import java.net.UnknownHostException;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.bukkit.configuration.ConfigurationSection;
import org.bukkit.configuration.file.FileConfiguration;

/** Reads config.yml into {@link VoiceSettings} and explains mistakes in plain English. */
final class ConfigLoader {
    private ConfigLoader() {}

    record Result(VoiceSettings settings, List<String> errors) {
        boolean ok() {
            return errors.isEmpty();
        }
    }

    private static final String FILE = "plugins/VoltVoice/config.yml";

    static Result load(FileConfiguration c) {
        List<String> errors = new ArrayList<>();

        String serverId = c.getString("server.id", "my-server");
        String host = c.getString("server.host", "").trim();
        int serverPort = c.getInt("server.port", 25565);
        int udpPort = c.getInt("udp.port", 24454);
        String bind = c.getString("udp.bind-address", "0.0.0.0").trim();
        int localPort = c.getInt("udp.local-port", 0);
        int range = c.getInt("voice.range", 48);
        boolean alsoProx = c.getBoolean("voice.group-also-proximity", false);
        int rate = c.getInt("voice.max-packet-rate", 100);
        boolean groups = c.getBoolean("groups.enabled", true);
        int maxGroups = c.getInt("groups.max-groups", 50);
        int maxSize = c.getInt("groups.max-group-size", 32);
        int maxName = c.getInt("groups.max-name-length", 32);

        if (udpPort < 1 || udpPort > 65535) {
            errors.add("udp.port must be a number from 1 to 65535 (it is " + udpPort + "). Fix it in " + FILE + ".");
        }
        if (localPort < 0 || localPort > 65535) {
            errors.add("udp.local-port must be 0 (same as udp.port) or a number from 1 to 65535 (it is "
                    + localPort + "). Fix it in " + FILE + ".");
        }
        if (bind.isEmpty()) {
            bind = "0.0.0.0";
        }
        try {
            InetAddress.getByName(bind);
        } catch (UnknownHostException e) {
            errors.add("udp.bind-address \"" + bind + "\" is not a valid address. Use \"0.0.0.0\" unless you know"
                    + " you need something else. Fix it in " + FILE + ".");
        }
        if (host.length() > 0 && host.getBytes(java.nio.charset.StandardCharsets.UTF_8).length > 64) {
            errors.add("server.host is too long (max 64 characters). Fix it in " + FILE + ".");
        }
        if (range < 1 || range > 65535) {
            errors.add("voice.range must be from 1 to 65535 blocks (it is " + range + ").");
        }
        if (rate < 1) {
            errors.add("voice.max-packet-rate must be at least 1 (it is " + rate + "). 100 is a good value.");
        }
        if (maxGroups < 0 || maxGroups > 1000) {
            errors.add("groups.max-groups must be from 0 to 1000 (it is " + maxGroups + ").");
        }
        if (maxSize < 1 || maxSize > 255) {
            errors.add("groups.max-group-size must be from 1 to 255 (it is " + maxSize + ").");
        }
        if (maxName < 1 || maxName > Protocol.MAX_NAME_CHARS) {
            errors.add("groups.max-name-length must be from 1 to " + Protocol.MAX_NAME_CHARS + " (it is "
                    + maxName + ").");
        }

        Map<String, String> messages = new HashMap<>(VoiceSettings.DEFAULT_MESSAGES);
        ConfigurationSection ms = c.getConfigurationSection("messages");
        if (ms != null) {
            for (String k : ms.getKeys(false)) {
                String v = ms.getString(k);
                if (v != null) {
                    messages.put(k, v);
                }
            }
        }

        if (!errors.isEmpty()) {
            return new Result(null, errors);
        }
        return new Result(
                new VoiceSettings(
                        serverId, host, serverPort, udpPort, bind, localPort, range, alsoProx, rate, groups,
                        maxGroups, maxSize, maxName, Map.copyOf(messages)),
                errors);
    }
}
