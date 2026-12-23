package io.kestrel.companion;

import android.app.Activity;
import android.graphics.Color;
import android.os.Bundle;
import android.text.InputType;
import android.widget.*;
import java.io.*;
import java.net.*;
import java.nio.charset.StandardCharsets;
import javax.net.ssl.*;
import org.json.JSONObject;

/** Offline-first native shell. Pairing credentials live only in this activity. */
public class Main extends Activity {
    private LinearLayout panel;
    private EditText link;
    private TextView state, host, stats;
    private Button pair, refresh, pause, resume, trip, revoke;
    private String origin, cookie;
    private boolean busy, controls;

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

    @Override public void onCreate(Bundle saved) {
        super.onCreate(saved);
        ScrollView screen = new ScrollView(this);
        panel = new LinearLayout(this);
        panel.setOrientation(LinearLayout.VERTICAL);
        panel.setPadding(dp(22),dp(46),dp(22),dp(42));
        panel.setBackgroundColor(Color.rgb(244,246,243));
        screen.addView(panel);
        label("Magpie-Rust Companion",26);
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
        setContentView(screen);
        sync();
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
                if (raw == null || !raw.split(";")[0].matches("__Host-kestrel=[a-zA-Z0-9_-]{43}")) throw new IOException();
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
