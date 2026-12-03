package dev.volt.voice.core;

import java.util.Map;

/** Immutable, validated plugin settings (parsed from config.yml by the plugin). */
public record VoiceSettings(
        String serverId,
        String host,
        int serverPort,
        int udpPort,
        String bindAddress,
        int localPort,
        int range,
        boolean groupAlsoProximity,
        int maxPacketRate,
        boolean groupsEnabled,
        int maxGroups,
        int maxGroupSize,
        int maxNameLength,
        Map<String, String> messages) {

    /** Default texts of the MESSAGE toasts; config.yml can override every one of them. */
    public static final Map<String, String> DEFAULT_MESSAGES = Map.of(
            "groups-disabled", "Groups are disabled on this server.",
            "invalid-group-name", "Invalid group name.",
            "group-name-too-long", "Group name is too long (max {max} characters).",
            "password-too-long", "Password is too long (max 32 characters).",
            "group-exists", "A group with that name already exists.",
            "too-many-groups", "The server has reached its limit of groups.",
            "group-not-found", "Group not found.",
            "wrong-password", "Wrong password",
            "group-full", "That group is full.");

    public int effectiveLocalPort() {
        return localPort == 0 ? udpPort : localPort;
    }

    public GroupManager.Settings groupSettings() {
        return new GroupManager.Settings(groupsEnabled, maxGroups, maxGroupSize, maxNameLength);
    }

    public String message(String key) {
        String m = messages.get(key);
        return m != null ? m : DEFAULT_MESSAGES.getOrDefault(key, key);
    }

    public String messageKeyFor(GroupManager.Error e) {
        return switch (e) {
            case DISABLED -> "groups-disabled";
            case INVALID_NAME -> "invalid-group-name";
            case NAME_TOO_LONG -> "group-name-too-long";
            case PASSWORD_TOO_LONG -> "password-too-long";
            case EXISTS -> "group-exists";
            case TOO_MANY_GROUPS -> "too-many-groups";
            case NOT_FOUND -> "group-not-found";
            case WRONG_PASSWORD -> "wrong-password";
            case FULL -> "group-full";
        };
    }

    public String messageFor(GroupManager.Error e) {
        return message(messageKeyFor(e)).replace("{max}", Integer.toString(Math.min(Protocol.MAX_NAME_CHARS, maxNameLength)));
    }
}
