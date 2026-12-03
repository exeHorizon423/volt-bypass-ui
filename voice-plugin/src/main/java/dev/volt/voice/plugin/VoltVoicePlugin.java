package dev.volt.voice.plugin;

import dev.volt.voice.core.ControlCodec;
import dev.volt.voice.core.GroupManager;
import dev.volt.voice.core.Protocol;
import dev.volt.voice.core.Relay;
import dev.volt.voice.core.Session;
import dev.volt.voice.core.SessionRegistry;
import dev.volt.voice.core.UdpServer;
import dev.volt.voice.core.VoiceSettings;
import java.net.BindException;
import java.net.DatagramSocket;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import net.kyori.adventure.text.Component;
import org.bukkit.Bukkit;
import org.bukkit.command.Command;
import org.bukkit.command.CommandSender;
import org.bukkit.entity.Player;
import org.bukkit.event.EventHandler;
import org.bukkit.event.Listener;
import org.bukkit.event.player.PlayerJoinEvent;
import org.bukkit.event.player.PlayerQuitEvent;
import org.bukkit.event.player.PlayerRegisterChannelEvent;
import org.bukkit.plugin.IllegalPluginAccessException;
import org.bukkit.plugin.java.JavaPlugin;
import org.bukkit.plugin.messaging.PluginMessageListener;
import org.bukkit.scheduler.BukkitTask;

/**
 * VoltVoice: control channel on the main thread, audio relay on UDP threads.
 * The UDP side never calls Bukkit; it reads {@link #snapshot} and the session registry.
 */
public final class VoltVoicePlugin extends JavaPlugin implements Listener, PluginMessageListener {
    private static final int HELLO_DELAY_TICKS = 20;
    private static final int SNAPSHOT_PERIOD_TICKS = 5;
    private static final int UDP_WORKERS = 2;

    private volatile VoiceSettings settings;
    private volatile Map<UUID, Relay.Loc> snapshot = Map.of();
    private final SessionRegistry sessions = new SessionRegistry();
    private final GroupManager groups = new GroupManager(() -> {
        VoiceSettings s = settings;
        return s == null ? new GroupManager.Settings(false, 0, 0, 0) : s.groupSettings();
    });
    private UdpServer udp;
    private BukkitTask snapshotTask;

    @Override
    public void onEnable() {
        saveDefaultConfig();
        reloadConfig();
        ConfigLoader.Result cfg = ConfigLoader.load(getConfig());
        if (!cfg.ok()) {
            getLogger().severe("VoltVoice cannot start because config.yml has a problem:");
            for (String e : cfg.errors()) {
                getLogger().severe("  - " + e);
            }
            getServer().getPluginManager().disablePlugin(this);
            return;
        }
        settings = cfg.settings();

        DatagramSocket socket = bindSocket(settings);
        if (socket == null) {
            getServer().getPluginManager().disablePlugin(this);
            return;
        }
        udp = new UdpServer(socket, sessions, groups, () -> snapshot, () -> settings, this::onFirstContact, UDP_WORKERS);
        udp.start();

        getServer().getMessenger().registerOutgoingPluginChannel(this, Protocol.CHANNEL);
        getServer().getMessenger().registerIncomingPluginChannel(this, Protocol.CHANNEL, this);
        getServer().getPluginManager().registerEvents(this, this);

        snapshotTask = getServer().getScheduler().runTaskTimer(this, this::refreshSnapshot, 1L, SNAPSHOT_PERIOD_TICKS);

        if (getCommand("voltvoice") != null) {
            getCommand("voltvoice").setExecutor(this::onVoltVoiceCommand);
            getCommand("voltvoice").setTabCompleter((s, c, l, a) -> a.length == 1 ? List.of("reload", "status") : List.<String>of());
        }

        VoiceSettings s = settings;
        String where = s.host().isEmpty() ? "your server address" : s.host();
        getLogger().info("Voice listening on UDP " + s.bindAddress() + ":" + s.effectiveLocalPort()
                + " (players connect to " + where + ":" + s.udpPort() + ")");
        if (s.host().isEmpty()) {
            getLogger().info("server.host is empty: players will use the address they joined the server with."
                    + " Remember to open UDP port " + s.udpPort() + " in your host's panel/firewall.");
        }
        // After /reload of the server, give players who are already online a session too.
        for (Player p : Bukkit.getOnlinePlayers()) {
            getServer().getScheduler().runTaskLater(this, () -> startSession(p), HELLO_DELAY_TICKS);
        }
    }

    private DatagramSocket bindSocket(VoiceSettings s) {
        int port = s.effectiveLocalPort();
        try {
            DatagramSocket socket = new DatagramSocket(null);
            try {
                socket.setReceiveBufferSize(1 << 20);
                socket.bind(new InetSocketAddress(InetAddress.getByName(s.bindAddress()), port));
            } catch (Exception e) {
                socket.close();
                throw e;
            }
            return socket;
        } catch (BindException e) {
            String what = s.localPort() == 0 ? "udp.port" : "udp.local-port";
            getLogger().severe("UDP port " + port + " is already in use (or not allowed on " + s.bindAddress()
                    + "). Change " + what + " in plugins/VoltVoice/config.yml and restart the server.");
        } catch (Exception e) {
            getLogger().severe("Could not open UDP port " + port + " on " + s.bindAddress() + ": " + e.getMessage()
                    + ". Check udp.port and udp.bind-address in plugins/VoltVoice/config.yml.");
        }
        return null;
    }

    @Override
    public void onDisable() {
        if (snapshotTask != null) {
            snapshotTask.cancel();
            snapshotTask = null;
        }
        if (udp != null) {
            udp.close();
            udp = null;
        }
        getServer().getMessenger().unregisterIncomingPluginChannel(this);
        getServer().getMessenger().unregisterOutgoingPluginChannel(this);
        for (Session s : new ArrayList<>(sessions.all())) {
            sessions.remove(s.player);
            groups.remove(s.player);
        }
        snapshot = Map.of();
    }

    // ---- snapshot (main thread) ----

    private void refreshSnapshot() {
        Map<UUID, Relay.Loc> m = new HashMap<>();
        for (Player p : Bukkit.getOnlinePlayers()) {
            m.put(p.getUniqueId(), locOf(p));
        }
        snapshot = m;
    }

    private static Relay.Loc locOf(Player p) {
        var l = p.getLocation();
        return new Relay.Loc(l.getWorld().getUID(), l.getX(), l.getY(), l.getZ());
    }

    // ---- join / quit ----

    @EventHandler
    public void onJoin(PlayerJoinEvent e) {
        Player p = e.getPlayer();
        getServer().getScheduler().runTaskLater(this, () -> startSession(p), HELLO_DELAY_TICKS);
    }

    @EventHandler
    public void onQuit(PlayerQuitEvent e) {
        UUID id = e.getPlayer().getUniqueId();
        sessions.remove(id);
        for (UUID other : groups.remove(id)) {
            sendGroupState(other);
        }
        Map<UUID, Relay.Loc> m = new HashMap<>(snapshot);
        m.remove(id);
        snapshot = m;
    }

    /** A client that registers the channel late has missed the HELLO: send it again. */
    @EventHandler
    public void onRegister(PlayerRegisterChannelEvent e) {
        if (!Protocol.CHANNEL.equals(e.getChannel())) {
            return;
        }
        Session s = sessions.byPlayer(e.getPlayer().getUniqueId());
        if (s != null && !s.isActive()) {
            sendHello(e.getPlayer(), s);
        }
    }

    private void startSession(Player p) {
        if (!p.isOnline() || sessions.byPlayer(p.getUniqueId()) != null) {
            return;
        }
        Session s = sessions.create(p.getUniqueId(), p.getName());
        Map<UUID, Relay.Loc> m = new HashMap<>(snapshot);
        m.put(p.getUniqueId(), locOf(p));
        snapshot = m;
        sendHello(p, s);
    }

    private void sendHello(Player p, Session s) {
        VoiceSettings cfg = settings;
        send(p, ControlCodec.hello(cfg.udpPort(), s.sessionId & 0xFFFFFFFFL, s.key, cfg.range(),
                cfg.groupsEnabled(), cfg.host()));
    }

    private void send(Player p, byte[] payload) {
        try {
            p.sendPluginMessage(this, Protocol.CHANNEL, payload);
        } catch (RuntimeException ignored) {
            // player gone or channel not accepted: nothing to do
        }
    }

    // ---- first contact (UDP thread -> main thread) ----

    private void onFirstContact(Session s) {
        try {
            getServer().getScheduler().runTask(this, () -> {
                if (sessions.byPlayer(s.player) == s) {
                    announceActivation(s);
                }
            });
        } catch (IllegalPluginAccessException ignored) {
            // plugin is shutting down
        }
    }

    // ---- flags ----

    private List<ControlCodec.FlagEntry> allFlags() {
        List<ControlCodec.FlagEntry> l = new ArrayList<>();
        for (Session s : sessions.all()) {
            if (s.isActive()) {
                l.add(new ControlCodec.FlagEntry(s.player, s.flags()));
            }
        }
        return l;
    }

    /** First time this player is known: full list to them, just their entry to everyone else. */
    private void announceActivation(Session s) {
        Player joiner = Bukkit.getPlayer(s.player);
        if (joiner != null) {
            send(joiner, ControlCodec.playerFlags(allFlags()));
        }
        broadcastDelta(s, false);
    }

    private void broadcastDelta(Session s, boolean includeSelf) {
        byte[] msg = ControlCodec.playerFlags(List.of(new ControlCodec.FlagEntry(s.player, s.flags())));
        for (Player p : Bukkit.getOnlinePlayers()) {
            if (includeSelf || !p.getUniqueId().equals(s.player)) {
                send(p, msg);
            }
        }
    }

    // ---- incoming control messages (main thread) ----

    @Override
    public void onPluginMessageReceived(String channel, Player player, byte[] message) {
        if (!Protocol.CHANNEL.equals(channel)) {
            return;
        }
        Session s = sessions.byPlayer(player.getUniqueId());
        if (s == null) {
            return;
        }
        ControlCodec.ClientMessage m = ControlCodec.decodeClient(message);
        if (m == null) {
            return;
        }
        VoiceSettings cfg = settings;
        UUID id = player.getUniqueId();
        if (m instanceof ControlCodec.SetFlags sf) {
            int before = s.flags();
            s.flags(sf.flags());
            if (s.activate()) {
                announceActivation(s);
            } else if (s.flags() != before) {
                broadcastDelta(s, true);
            }
        } else if (m instanceof ControlCodec.GroupCreate gc) {
            applyGroupResult(player, cfg, groups.create(id, gc.name(), gc.password()));
        } else if (m instanceof ControlCodec.GroupJoin gj) {
            applyGroupResult(player, cfg, groups.join(id, gj.name(), gj.password()));
        } else if (m instanceof ControlCodec.GroupLeave) {
            applyGroupResult(player, cfg, groups.leave(id));
        } else if (m instanceof ControlCodec.GroupListReq) {
            send(player, ControlCodec.groupList(cfg.groupsEnabled() ? groups.list() : List.of()));
        }
    }

    private void applyGroupResult(Player actor, VoiceSettings cfg, GroupManager.Result r) {
        if (!r.ok()) {
            send(actor, ControlCodec.message(cfg.messageFor(r.error())));
            return;
        }
        for (UUID u : r.toNotify()) {
            sendGroupState(u);
        }
    }

    private void sendGroupState(UUID id) {
        Player p = Bukkit.getPlayer(id);
        if (p == null) {
            return;
        }
        GroupManager.View v = groups.viewOf(id);
        if (v == null) {
            send(p, ControlCodec.groupState(null, false, List.of()));
            return;
        }
        List<ControlCodec.GroupMember> members = new ArrayList<>();
        for (UUID m : v.members()) {
            Session ms = sessions.byPlayer(m);
            if (ms != null) {
                members.add(new ControlCodec.GroupMember(m, ms.name));
            }
        }
        send(p, ControlCodec.groupState(v.name(), v.hasPassword(), members));
    }

    // ---- /voltvoice ----

    private boolean onVoltVoiceCommand(CommandSender sender, Command cmd, String label, String[] args) {
        if (!sender.hasPermission("voltvoice.admin")) {
            sender.sendMessage(Component.text("You do not have permission to do that."));
            return true;
        }
        String sub = args.length == 0 ? "status" : args[0].toLowerCase(java.util.Locale.ROOT);
        switch (sub) {
            case "reload" -> reload(sender);
            case "status" -> status(sender);
            default -> sender.sendMessage(Component.text("Usage: /" + label + " <reload|status>"));
        }
        return true;
    }

    private void reload(CommandSender sender) {
        reloadConfig();
        ConfigLoader.Result cfg = ConfigLoader.load(getConfig());
        if (!cfg.ok()) {
            sender.sendMessage(Component.text("VoltVoice: config not reloaded, it has problems:"));
            for (String e : cfg.errors()) {
                sender.sendMessage(Component.text("  - " + e));
            }
            return;
        }
        VoiceSettings old = settings;
        VoiceSettings now = cfg.settings();
        settings = now;
        sender.sendMessage(Component.text("VoltVoice: config reloaded."));
        if (old.udpPort() != now.udpPort()
                || old.localPort() != now.localPort()
                || !old.bindAddress().equals(now.bindAddress())) {
            sender.sendMessage(Component.text(
                    "VoltVoice: a UDP port or bind address change needs a server restart to take effect."));
        }
        if (!old.host().equals(now.host()) || old.udpPort() != now.udpPort() || old.range() != now.range()) {
            sender.sendMessage(Component.text(
                    "VoltVoice: players already online keep their old connection details until they rejoin."));
        }
    }

    private void status(CommandSender sender) {
        int active = 0;
        for (Session s : sessions.all()) {
            if (s.isActive()) {
                active++;
            }
        }
        VoiceSettings s = settings;
        sender.sendMessage(Component.text("VoltVoice: " + sessions.count() + " sessions (" + active
                + " connected), " + groups.count() + " groups. UDP " + s.bindAddress() + ":"
                + s.effectiveLocalPort() + " (public port " + s.udpPort() + ")."));
    }
}
