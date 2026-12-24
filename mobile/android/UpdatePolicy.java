package io.kestrel.companion;

/**
 * Pure-Java stable-release update policy shared by Android Companion and unit tests.
 * Zero Android dependencies so it runs directly on standard JDK in CI.
 */
public final class UpdatePolicy {
    public static final String RELEASE_API_URL =
        "https://api.github.com/repos/wnzai/magpie-rust/releases/latest";
    public static final String RELEASES_BASE_URL =
        "https://github.com/wnzai/magpie-rust/releases";
    public static final long AUTO_CHECK_INTERVAL_MS = 24L * 60L * 60L * 1000L;
    public static final long MIN_BACKOFF_MS = 15L * 60L * 1000L;
    public static final long DEFAULT_BACKOFF_MS = 60L * 60L * 1000L;
    public static final long MAX_BACKOFF_MS = 24L * 60L * 60L * 1000L;

    private UpdatePolicy() {}

    public static int[] parseStable(String raw) {
        if (raw == null) return null;
        String s = raw.trim();
        if (s.startsWith("v")) s = s.substring(1);
        if (s.isEmpty() || s.indexOf('-') >= 0 || s.indexOf('+') >= 0) return null;
        String[] parts = s.split("\\.", -1);
        if (parts.length != 3) return null;
        int[] nums = new int[3];
        for (int i = 0; i < 3; i++) {
            String p = parts[i];
            if (p.isEmpty() || (p.length() > 1 && p.charAt(0) == '0')) return null;
            for (int j = 0; j < p.length(); j++) {
                char c = p.charAt(j);
                if (c < '0' || c > '9') return null;
            }
            try {
                nums[i] = Integer.parseInt(p);
            } catch (NumberFormatException e) {
                return null;
            }
        }
        return nums;
    }

    public static String normalizeStable(String raw) {
        int[] v = parseStable(raw);
        return v == null ? null : (v[0] + "." + v[1] + "." + v[2]);
    }

    /** Returns true only when candidate is a strict stable release newer than current. */
    public static boolean isNewerStable(String currentRaw, String candidateRaw) {
        int[] cand = parseStable(candidateRaw);
        if (cand == null) return false;
        if (currentRaw == null) return false;
        String curTrim = currentRaw.trim();
        if (curTrim.startsWith("v")) curTrim = curTrim.substring(1);
        int dash = curTrim.indexOf('-');
        boolean curPre = dash >= 0;
        String curCore = curPre ? curTrim.substring(0, dash) : curTrim;
        int[] cur = parseStable(curCore);
        if (cur == null) return false;
        for (int i = 0; i < 3; i++) {
            if (cand[i] != cur[i]) return cand[i] > cur[i];
        }
        // Same major.minor.patch: stable candidate beats prerelease current.
        return curPre;
    }

    public static boolean shouldAutoCheck(
            long nowMs,
            long lastCheckedMs,
            long backoffUntilMs,
            boolean autoEnabled) {
        if (!autoEnabled) return false;
        if (nowMs < backoffUntilMs) return false;
        if (lastCheckedMs <= 0) return true;
        return (nowMs - lastCheckedMs) >= AUTO_CHECK_INTERVAL_MS;
    }

    public static boolean shouldShowBanner(
            String currentVersion,
            String latestVersion,
            String skippedVersion,
            String dismissedVersion) {
        String normLatest = normalizeStable(latestVersion);
        if (normLatest == null) return false;
        if (!isNewerStable(currentVersion, normLatest)) return false;
        if (normLatest.equals(normalizeStable(skippedVersion))) return false;
        if (normLatest.equals(normalizeStable(dismissedVersion))) return false;
        return true;
    }

    public static String sanitizeReleaseUrl(String candidate, String latestVersion) {
        if (candidate != null
                && candidate.startsWith(RELEASES_BASE_URL)
                && !candidate.contains(" ")
                && !candidate.contains("\n")
                && !candidate.contains("\r")) {
            return candidate;
        }
        String norm = normalizeStable(latestVersion);
        return norm != null ? (RELEASES_BASE_URL + "/tag/v" + norm) : (RELEASES_BASE_URL + "/latest");
    }

    public static long computeBackoffUntilMs(long nowMs, String retryAfterHeader, String rateLimitResetHeader) {
        if (retryAfterHeader != null) {
            try {
                long secs = Long.parseLong(retryAfterHeader.trim());
                long delta = Math.max(MIN_BACKOFF_MS, Math.min(MAX_BACKOFF_MS, secs * 1000L));
                return nowMs + delta;
            } catch (NumberFormatException ignored) {}
        }
        if (rateLimitResetHeader != null) {
            try {
                long resetMs = Long.parseLong(rateLimitResetHeader.trim()) * 1000L;
                if (resetMs > nowMs) {
                    long delta = Math.max(MIN_BACKOFF_MS, Math.min(MAX_BACKOFF_MS, resetMs - nowMs));
                    return nowMs + delta;
                }
            } catch (NumberFormatException ignored) {}
        }
        return nowMs + DEFAULT_BACKOFF_MS;
    }
}
