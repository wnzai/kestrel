package io.kestrel.companion;

import android.app.Activity;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageInfo;
import android.content.res.Configuration;
import android.graphics.Color;
import android.graphics.Insets;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.text.InputType;
import android.view.Gravity;
import android.view.View;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.widget.*;
import java.io.*;
import java.net.*;
import java.nio.charset.StandardCharsets;
import javax.net.ssl.*;
import org.json.JSONObject;

/**
 * Offline-first native shell. Pairing credentials live only in this activity (RAM-only).
 * Optional stable-release update checks query GitHub's public releases/latest endpoint
 * with zero user/device data, strict 3 s timeout, 24 h cooldown, and never auto-install.
 */
public class Main extends Activity {
    private static final int SURFACE_BG = Color.rgb(244, 246, 243);
    private static final int DARK_NAV_BG = Color.rgb(28, 32, 33);
    private static final String UPDATE_PREFS = "magpie_update_prefs";
    private static final String PREF_AUTO_CHECK = "auto_check";
    private static final String PREF_LAST_CHECK = "last_check_ms";
    private static final String PREF_BACKOFF_UNTIL = "backoff_until_ms";
    private static final String PREF_LATEST_VER = "latest_version";
    private static final String PREF_RELEASE_URL = "release_url";
    private static final String PREF_SKIPPED_VER = "skipped_version";
    private static final String PREF_DISMISSED_VER = "dismissed_version";

    private LinearLayout panel, updateBanner;
    private EditText link;
    private TextView state, host, stats, updateBannerText, updateStatus;
    private Button pair, refresh, pause, resume, trip, revoke;
    private Button checkUpdateBtn, downloadUpdateBtn, skipUpdateBtn, dismissUpdateBtn;
    private CheckBox autoCheckBox;
    private String origin, cookie, appVersion, latestVersion, releaseUrl;
    private boolean busy, controls, checkingUpdate;

    private int dp(int value) {
        return Math.round(getResources().getDisplayMetrics().density * value);
    }

    private TextView label(String text, int size) {
        TextView v = new TextView(this);
        v.setText(text);
        v.setTextSize(size);
        v.setTextColor(Color.rgb(20,46,48));
        v.setPadding(0,dp(6),0,dp(6));
        panel.addView(v);
        return v;
    }

    private Button button(String title, String action) {
        Button b = new Button(this);
        b.setText(title);
        b.setAllCaps(false);
        b.setOnClickListener(v -> send(action));
        panel.addView(b);
        return b;
    }

    private SharedPreferences updatePrefs() {
        return getSharedPreferences(UPDATE_PREFS, MODE_PRIVATE);
    }

    private String resolveAppVersion() {
        try {
            PackageInfo info = getPackageManager().getPackageInfo(getPackageName(), 0);
            if (info != null && info.versionName != null && !info.versionName.trim().isEmpty()) {
                return info.versionName.trim();
            }
        } catch (Exception ignored) {}
        return "0.9.11";
    }

    @Override public void onCreate(Bundle saved) {
        super.onCreate(saved);
        appVersion = resolveAppVersion();
        ScrollView screen = new ScrollView(this);
        screen.setFillViewport(true);
        screen.setBackgroundColor(SURFACE_BG);
        panel = new LinearLayout(this);
        panel.setOrientation(LinearLayout.VERTICAL);
        panel.setPadding(dp(22),dp(46),dp(22),dp(42));
        panel.setBackgroundColor(SURFACE_BG);
        screen.addView(panel);
        label("Magpie-Rust Companion v" + appVersion,24);

        // Non-intrusive update banner (hidden unless a newer unskipped stable release exists).
        updateBanner = new LinearLayout(this);
        updateBanner.setOrientation(LinearLayout.VERTICAL);
        updateBanner.setPadding(dp(12), dp(10), dp(12), dp(10));
        updateBanner.setBackgroundColor(Color.rgb(230, 240, 255));
        updateBanner.setVisibility(View.GONE);
        updateBannerText = new TextView(this);
        updateBannerText.setTextSize(14);
        updateBannerText.setTextColor(Color.rgb(20, 46, 48));
        updateBanner.addView(updateBannerText);
        LinearLayout bannerActions = new LinearLayout(this);
        bannerActions.setOrientation(LinearLayout.HORIZONTAL);
        downloadUpdateBtn = new Button(this);
        downloadUpdateBtn.setText("Download");
        downloadUpdateBtn.setAllCaps(false);
        downloadUpdateBtn.setOnClickListener(v -> openReleasePage());
        skipUpdateBtn = new Button(this);
        skipUpdateBtn.setText("Skip");
        skipUpdateBtn.setAllCaps(false);
        skipUpdateBtn.setOnClickListener(v -> skipCurrentUpdate());
        dismissUpdateBtn = new Button(this);
        dismissUpdateBtn.setText("Dismiss");
        dismissUpdateBtn.setAllCaps(false);
        dismissUpdateBtn.setOnClickListener(v -> dismissCurrentUpdate());
        bannerActions.addView(downloadUpdateBtn);
        bannerActions.addView(skipUpdateBtn);
        bannerActions.addView(dismissUpdateBtn);
        updateBanner.addView(bannerActions);
        panel.addView(updateBanner);

        state = label("Offline · Not paired",20);
        state.setTextColor(Color.rgb(9,107,96));
        host = label("Last upstream  —",18);
        stats = label("Recent requests  —    Errors  —",15);
        link = new EditText(this);
        link.setHint("Paste private HTTPS pairing link");
        link.setSingleLine(true);
        // setSingleLine replaces the transformation method on Android 12.
        link.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD);
        link.setTransformationMethod(android.text.method.PasswordTransformationMethod.getInstance());
        link.setSaveEnabled(false);
        link.setImportantForAutofill(EditText.IMPORTANT_FOR_AUTOFILL_NO);
        panel.addView(link);
        pair = button("Pair / Retry","pair");
        refresh = button("Refresh status","status");
        pause = button("Pause new requests","pause");
        resume = button("Resume","resume");
        trip = button("Open circuit","trip");
        revoke = button("Revoke pairing","revoke");
        label("Copy the QR link from your scanner. Use a trusted LAN certificate. Closing this screen clears the local session. Revoke before leaving to end server access.",14);

        // Updates controls (manual check + opt-out toggle; never auto-installs or uploads user data).
        checkUpdateBtn = new Button(this);
        checkUpdateBtn.setText("Check for updates");
        checkUpdateBtn.setAllCaps(false);
        checkUpdateBtn.setOnClickListener(v -> checkForUpdates(true));
        panel.addView(checkUpdateBtn);

        autoCheckBox = new CheckBox(this);
        autoCheckBox.setText("Auto-check stable updates (24 h, no user data)");
        autoCheckBox.setChecked(updatePrefs().getBoolean(PREF_AUTO_CHECK, true));
        autoCheckBox.setOnCheckedChangeListener((btn, checked) ->
            updatePrefs().edit().putBoolean(PREF_AUTO_CHECK, checked).apply()
        );
        panel.addView(autoCheckBox);

        updateStatus = label("Updates: v" + appVersion + " · GitHub stable releases only (no silent install)", 13);
        FrameLayout root = new FrameLayout(this);
        root.setBackgroundColor(SURFACE_BG);
        root.addView(screen, new FrameLayout.LayoutParams(
            FrameLayout.LayoutParams.MATCH_PARENT,
            FrameLayout.LayoutParams.MATCH_PARENT
        ));
        View navBarScrim = new View(this);
        navBarScrim.setBackgroundColor(DARK_NAV_BG);
        navBarScrim.setVisibility(View.GONE);
        navBarScrim.setClickable(false);
        navBarScrim.setFocusable(false);
        root.addView(navBarScrim, new FrameLayout.LayoutParams(
            FrameLayout.LayoutParams.MATCH_PARENT,
            0,
            Gravity.BOTTOM
        ));
        setContentView(root);
        applySystemBarsAndInsets(root, navBarScrim);
        sync();
        renderCachedUpdate();
        maybeAutoCheckUpdate();
    }

    @Override public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) applyLightSystemBars();
    }

    private boolean isSystemDarkMode() {
        return (getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK)
            == Configuration.UI_MODE_NIGHT_YES;
    }

    @SuppressWarnings("deprecation")
    private void applyLightSystemBars() {
        Window window = getWindow();
        if (window == null) return;
        boolean darkNav = isSystemDarkMode();
        View decor = window.getDecorView();
        decor.setBackgroundColor(SURFACE_BG);
        if (Build.VERSION.SDK_INT >= 29) {
            // Avoid Android 15 painting a light-theme translucent white scrim over our dark nav bar
            // background when the system is in dark mode.
            window.setNavigationBarContrastEnforced(false);
        }
        if (Build.VERSION.SDK_INT < 35) {
            window.setStatusBarColor(SURFACE_BG);
            window.setNavigationBarColor(darkNav ? DARK_NAV_BG : SURFACE_BG);
        }
        if (Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController controller = window.getInsetsController();
            if (controller != null) {
                int mask = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                    | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
                int appearance = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                    | (darkNav ? 0 : WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS);
                controller.setSystemBarsAppearance(appearance, mask);
            }
        } else {
            int flags = decor.getSystemUiVisibility() | View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
            if (darkNav) {
                flags &= ~View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
            } else {
                flags |= View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
            }
            decor.setSystemUiVisibility(flags);
        }
    }

    @SuppressWarnings("deprecation")
    private void applySystemBarsAndInsets(View root, View navBarScrim) {
        applyLightSystemBars();
        root.setOnApplyWindowInsetsListener((v, insets) -> {
            int topInset, bottomInset, leftInset, rightInset, navBottom;
            if (Build.VERSION.SDK_INT >= 30) {
                Insets bars = insets.getInsets(
                    WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout()
                );
                topInset = bars.top;
                bottomInset = bars.bottom;
                leftInset = bars.left;
                rightInset = bars.right;
                navBottom = insets.getInsets(WindowInsets.Type.navigationBars()).bottom;
            } else {
                topInset = insets.getSystemWindowInsetTop();
                bottomInset = insets.getSystemWindowInsetBottom();
                leftInset = insets.getSystemWindowInsetLeft();
                rightInset = insets.getSystemWindowInsetRight();
                navBottom = bottomInset;
            }
            panel.setPadding(
                dp(22) + leftInset,
                dp(18) + topInset,
                dp(22) + rightInset,
                dp(24) + bottomInset
            );
            FrameLayout.LayoutParams lp = (FrameLayout.LayoutParams) navBarScrim.getLayoutParams();
            if (isSystemDarkMode() && navBottom > 0) {
                if (lp.height != navBottom) {
                    lp.height = navBottom;
                    navBarScrim.setLayoutParams(lp);
                }
                navBarScrim.setVisibility(View.VISIBLE);
            } else {
                navBarScrim.setVisibility(View.GONE);
            }
            return insets;
        });
        root.requestApplyInsets();
    }

    private void renderCachedUpdate() {
        SharedPreferences prefs = updatePrefs();
        latestVersion = prefs.getString(PREF_LATEST_VER, null);
        releaseUrl = UpdatePolicy.sanitizeReleaseUrl(prefs.getString(PREF_RELEASE_URL, null), latestVersion);
        String skipped = prefs.getString(PREF_SKIPPED_VER, null);
        String dismissed = prefs.getString(PREF_DISMISSED_VER, null);
        if (UpdatePolicy.shouldShowBanner(appVersion, latestVersion, skipped, dismissed)) {
            updateBannerText.setText("Stable update available: v" + latestVersion + " (current v" + appVersion + ")");
            updateBanner.setVisibility(View.VISIBLE);
        } else {
            updateBanner.setVisibility(View.GONE);
        }
    }

    private void maybeAutoCheckUpdate() {
        SharedPreferences prefs = updatePrefs();
        long now = System.currentTimeMillis();
        boolean auto = prefs.getBoolean(PREF_AUTO_CHECK, true);
        long last = prefs.getLong(PREF_LAST_CHECK, 0L);
        long backoff = prefs.getLong(PREF_BACKOFF_UNTIL, 0L);
        if (UpdatePolicy.shouldAutoCheck(now, last, backoff, auto)) {
            checkForUpdates(false);
        }
    }

    private void openReleasePage() {
        String url = UpdatePolicy.sanitizeReleaseUrl(releaseUrl, latestVersion);
        try {
            startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url)));
        } catch (Exception e) {
            updateStatus.setText("Open in browser: " + url);
        }
    }

    private void skipCurrentUpdate() {
        if (latestVersion != null) {
            updatePrefs().edit().putString(PREF_SKIPPED_VER, latestVersion).apply();
            updateStatus.setText("Skipped reminder for v" + latestVersion);
        }
        updateBanner.setVisibility(View.GONE);
    }

    private void dismissCurrentUpdate() {
        if (latestVersion != null) {
            updatePrefs().edit().putString(PREF_DISMISSED_VER, latestVersion).apply();
        }
        updateBanner.setVisibility(View.GONE);
    }

    private void checkForUpdates(boolean manual) {
        if (checkingUpdate) return;
        checkingUpdate = true;
        if (manual) {
            checkUpdateBtn.setEnabled(false);
            updateStatus.setText("Checking GitHub stable releases…");
        }
        Thread worker = new Thread(() -> {
            long now = System.currentTimeMillis();
            String message = null;
            HttpsURLConnection conn = null;
            try {
                conn = (HttpsURLConnection) new URL(UpdatePolicy.RELEASE_API_URL).openConnection();
                conn.setInstanceFollowRedirects(true);
                conn.setConnectTimeout(2000);
                conn.setReadTimeout(3000);
                conn.setUseCaches(false);
                // Privacy invariant: send no device, OS, version, or pairing information.
                conn.setRequestProperty("User-Agent", "magpie-rust-update-check");
                conn.setRequestProperty("Accept", "application/vnd.github+json");
                int code = conn.getResponseCode();
                if (code == 403 || code == 429) {
                    long until = UpdatePolicy.computeBackoffUntilMs(
                        now, conn.getHeaderField("Retry-After"), conn.getHeaderField("X-RateLimit-Reset")
                    );
                    updatePrefs().edit().putLong(PREF_BACKOFF_UNTIL, until).apply();
                    message = "Rate limited by GitHub; backing off automatically.";
                } else if (code == 200) {
                    ByteArrayOutputStream buf = new ByteArrayOutputStream();
                    try (InputStream in = conn.getInputStream()) {
                        byte[] chunk = new byte[1024];
                        int n;
                        while ((n = in.read(chunk)) != -1) {
                            if (buf.size() + n > 131072) throw new IOException("response too large");
                            buf.write(chunk, 0, n);
                        }
                    }
                    JSONObject doc = new JSONObject(buf.toString("UTF-8"));
                    boolean draft = doc.optBoolean("draft", false);
                    boolean prerelease = doc.optBoolean("prerelease", false);
                    String tag = doc.optString("tag_name", "");
                    String norm = (!draft && !prerelease) ? UpdatePolicy.normalizeStable(tag) : null;
                    String url = UpdatePolicy.sanitizeReleaseUrl(doc.optString("html_url", null), norm);
                    SharedPreferences.Editor ed = updatePrefs().edit()
                        .putLong(PREF_LAST_CHECK, now)
                        .putLong(PREF_BACKOFF_UNTIL, 0L);
                    if (norm != null) {
                        ed.putString(PREF_LATEST_VER, norm).putString(PREF_RELEASE_URL, url);
                        if (manual) ed.remove(PREF_DISMISSED_VER);
                    }
                    ed.apply();
                    if (norm != null && UpdatePolicy.isNewerStable(appVersion, norm)) {
                        message = "Update available: v" + norm + " — tap Download to open GitHub Releases.";
                    } else {
                        message = "Up to date (v" + appVersion + ").";
                    }
                } else {
                    message = "Offline or update check unavailable (HTTP " + code + ").";
                }
            } catch (Exception e) {
                message = "Offline or update server unreachable (LAN kill-switch unaffected).";
            } finally {
                if (conn != null) conn.disconnect();
            }
            final String finalMsg = message;
            runOnUiThread(() -> {
                checkingUpdate = false;
                checkUpdateBtn.setEnabled(true);
                renderCachedUpdate();
                if (manual && finalMsg != null) {
                    updateStatus.setText(finalMsg);
                }
            });
        });
        worker.setDaemon(true);
        worker.start();
    }

    private void sync() {
        boolean paired = cookie != null;
        link.setEnabled(!busy && !paired);
        pair.setEnabled(!busy && !paired);
        refresh.setEnabled(!busy && paired);
        revoke.setEnabled(!busy && paired);
        for (Button b : new Button[]{pause,resume,trip}) b.setEnabled(!busy && paired && controls);
    }

    private String parse(String value) throws Exception {
        URI uri = new URI(value);
        String ip = uri.getHost();
        if (!"https".equals(uri.getScheme()) || ip == null || !ip.matches("[0-9]{1,3}(\\.[0-9]{1,3}){3}")
                || uri.getRawUserInfo()!=null || uri.getRawQuery()!=null || !"/".equals(uri.getPath())
                || uri.getPort()<1 || uri.getPort()>65535 || uri.getRawFragment()==null
                || !uri.getRawFragment().matches("[a-zA-Z0-9_-]{43}")) throw new IllegalArgumentException();
        InetAddress addr = InetAddress.getByName(ip);
        if (!addr.isSiteLocalAddress() || !ip.equals(addr.getHostAddress())) throw new IllegalArgumentException();
        origin = "https://" + ip + ":" + uri.getPort();
        return uri.getRawFragment();
    }

    private JSONObject call(String action, String token) throws Exception {
        HttpsURLConnection conn = (HttpsURLConnection)new URL(origin + "/" + action).openConnection(Proxy.NO_PROXY);
        try {
            conn.setInstanceFollowRedirects(false);
            conn.setConnectTimeout(5000);
            conn.setReadTimeout(5000);
            conn.setUseCaches(false);
            if (cookie != null) conn.setRequestProperty("Cookie",cookie);
            if (!action.equals("status")) {
                conn.setRequestMethod("POST");
                conn.setRequestProperty("Origin",origin);
                byte[] body = token.getBytes(StandardCharsets.US_ASCII);
                conn.setDoOutput(true);
                conn.setFixedLengthStreamingMode(body.length);
                try (OutputStream out = conn.getOutputStream()) { out.write(body); }
            }
            int code = conn.getResponseCode();
            if (code == 403) { cookie = null; throw new SecurityException(); }
            if (code != (action.equals("status") ? 200 : 204)) throw new IOException();
            if (action.equals("pair")) {
                String raw = conn.getHeaderField("Set-Cookie");
                if (raw == null || !raw.split(";")[0].matches("__Host-magpie=[a-zA-Z0-9_-]{43}")) throw new IOException();
                cookie = raw.split(";")[0];
            }
            if (!action.equals("status")) return null;
            try (InputStream in = conn.getInputStream()) {
                ByteArrayOutputStream buf = new ByteArrayOutputStream();
                byte[] bytes = new byte[1024];
                int n;
                while ((n=in.read(bytes))!=-1) {
                    if (buf.size()+n>8192) throw new IOException();
                    buf.write(bytes,0,n);
                }
                return new JSONObject(buf.toString("UTF-8"));
            }
        } finally { conn.disconnect(); }
    }

    private void send(String action) {
        if (busy) return;
        String token = "";
        if (action.equals("pair")) {
            try { token=parse(link.getText().toString().trim()); }
            catch (Exception e) { state.setText("Invalid LAN address or QR link"); return; }
        }
        final String body=token;
        busy=true;
        sync();
        state.setText("Connecting…");
        host.setText("Last upstream  —");
        stats.setText("Recent requests  —    Errors  —");
        new Thread(() -> {
            try {
                if (!action.equals("status")) call(action,body);
                if (action.equals("revoke")) {
                    cookie=null;
                    finishRequest("Revoked",null);
                    return;
                }
                JSONObject data=call("status","");
                finishRequest("Paired · " + data.getString("mode"),data);
            } catch (SSLException e) {
                finishRequest("Certificate or TLS error · Check LAN trust and retry",null);
            } catch (SecurityException e) {
                finishRequest("Expired or denied · Scan a new QR",null);
            } catch (Exception e) {
                finishRequest("LAN or gateway unavailable · Retry",null);
            }
        }).start();
    }

    private void finishRequest(String message, JSONObject data) {
        runOnUiThread(() -> {
            busy=false;
            controls=data!=null && data.optBoolean("controls");
            if (cookie!=null) link.setText("");
            state.setText(message);
            if (data!=null) {
                host.setText("Last upstream  " + data.optString("host","—"));
                stats.setText("Recent requests  " + data.optInt("requests") + "    Errors  " + data.optInt("errors") + "    Failovers  " + data.optInt("failovers"));
            }
            sync();
        });
    }
}
