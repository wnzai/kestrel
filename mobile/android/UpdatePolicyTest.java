package io.kestrel.companion;

public final class UpdatePolicyTest {
    private static void check(boolean cond, String msg) {
        if (!cond) throw new AssertionError(msg);
    }

    public static void main(String[] args) {
        // Old -> New stable
        check(UpdatePolicy.isNewerStable("0.9.2", "v0.9.3"), "0.9.2 -> v0.9.3");
        check(UpdatePolicy.isNewerStable("0.9.2", "0.10.0"), "0.9.2 -> 0.10.0");
        check(UpdatePolicy.isNewerStable("0.9.3-rc.1", "0.9.3"), "prerelease -> matching stable");

        // Same / older / prerelease rejected
        check(!UpdatePolicy.isNewerStable("0.9.2", "v0.9.2"), "same version");
        check(!UpdatePolicy.isNewerStable("0.9.3", "v0.9.2"), "downgrade");
        check(!UpdatePolicy.isNewerStable("0.9.2", "v0.9.3-rc.1"), "prerelease candidate rejected");
        check(!UpdatePolicy.isNewerStable("0.9.2", "v1.0.0-alpha.1"), "alpha candidate rejected");
        check(!UpdatePolicy.isNewerStable("0.9.2", "bad"), "invalid tag rejected");

        // Rate limit & cooldown
        long now = 1_700_000_000_000L;
        check(UpdatePolicy.shouldAutoCheck(now, 0, 0, true), "first check allowed");
        check(!UpdatePolicy.shouldAutoCheck(now, 0, 0, false), "disabled blocks auto-check");
        check(!UpdatePolicy.shouldAutoCheck(now, now - 3600_000L, 0, true), "within 24h blocked");
        check(UpdatePolicy.shouldAutoCheck(now, now - UpdatePolicy.AUTO_CHECK_INTERVAL_MS, 0, true), "after 24h allowed");
        check(!UpdatePolicy.shouldAutoCheck(now, 0, now + 60_000L, true), "backoff blocks auto-check");

        // Skip & dismiss
        check(UpdatePolicy.shouldShowBanner("0.9.2", "0.9.3", null, null), "show banner for newer");
        check(!UpdatePolicy.shouldShowBanner("0.9.2", "0.9.3", "0.9.3", null), "skipped hides banner");
        check(!UpdatePolicy.shouldShowBanner("0.9.2", "0.9.3", null, "0.9.3"), "dismissed hides banner");
        check(UpdatePolicy.shouldShowBanner("0.9.2", "0.9.4", "0.9.3", "0.9.3"), "newer version re-shows banner");

        // URL sanitization
        check(UpdatePolicy.sanitizeReleaseUrl("https://evil.example/apk", "0.9.3")
                .equals("https://github.com/wnzai/magpie-rust/releases/tag/v0.9.3"), "reject untrusted host");
        check(UpdatePolicy.sanitizeReleaseUrl("https://github.com/wnzai/magpie-rust/releases/tag/v0.9.3", "0.9.3")
                .equals("https://github.com/wnzai/magpie-rust/releases/tag/v0.9.3"), "accept official release URL");

        // Backoff clamping
        long b = UpdatePolicy.computeBackoffUntilMs(now, "10", null);
        check(b == now + UpdatePolicy.MIN_BACKOFF_MS, "clamps small Retry-After to 15m");
        long b2 = UpdatePolicy.computeBackoffUntilMs(now, null, null);
        check(b2 == now + UpdatePolicy.DEFAULT_BACKOFF_MS, "defaults to 1h backoff");

        System.out.println("UpdatePolicyTest OK");
    }
}
