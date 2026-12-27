package app.zenvi.views;

// The interface question, asked with the smallest possible app: plain Android
// views, no AndroidX, no Google services, nothing beyond the OS. Three things
// have to hold on the phone before this can be the interface Zenvi ships on:
// the keyboard sits under the input rather than over it, Malayalam and Arabic
// are shaped and ordered by the platform, and text crosses the JNI boundary
// without losing a character.

import android.app.Activity;
import android.graphics.Color;
import android.os.Build;
import android.os.Bundle;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.ViewTreeObserver;
import android.view.inputmethod.EditorInfo;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

public class MainActivity extends Activity {
    static {
        System.loadLibrary("zenvi_views");
    }

    // The Rust core, reached through JNI. It converts UTF-16 to a Rust string
    // and back, so anything lost on the way shows up as a difference.
    private static native String roundTrip(String text);

    private LinearLayout log;
    private TextView status;
    private EditText input;
    private int lastHeight = -1;

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(Color.rgb(20, 20, 20));
        root.setPadding(24, 24, 24, 24);

        root.addView(line("Zenvi interface test: plain Android views, Rust core behind JNI", 15, Color.WHITE));
        root.addView(line("Android " + Build.VERSION.RELEASE + " (API " + Build.VERSION.SDK_INT + "), " + Build.MODEL, 12, Color.GRAY));

        status = line("", 12, Color.rgb(210, 200, 120));
        root.addView(status);

        ScrollView scroll = new ScrollView(this);
        log = new LinearLayout(this);
        log.setOrientation(LinearLayout.VERTICAL);
        scroll.addView(log);
        root.addView(scroll, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));

        // Both samples are drawn from what came back out of the Rust core, not
        // from the literal typed here, so the screen shows the core's output.
        String malayalam = roundTrip("എന്റെ ഫോണിൽ എല്ലാം ഓടണം, ഒരു അക്ഷരവും നഷ്ടപ്പെടരുത്.");
        root.addView(line(malayalam == null ? "(the core returned nothing for the Malayalam sample)" : malayalam, 18, Color.WHITE));
        String arabicText = roundTrip("العربية: كل شيء يعمل على الهاتف");
        TextView arabic = line(arabicText == null ? "(the core returned nothing for the Arabic sample)" : arabicText, 18, Color.WHITE);
        arabic.setTextDirection(View.TEXT_DIRECTION_RTL);
        arabic.setGravity(Gravity.END);
        root.addView(arabic);

        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);
        input = new EditText(this);
        input.setHint("Type here");
        input.setSingleLine(true);
        input.setImeOptions(EditorInfo.IME_ACTION_SEND);
        row.addView(input, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        Button send = new Button(this);
        send.setText("Send");
        row.addView(send);
        root.addView(row);
        setContentView(root);

        send.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                onSend();
            }
        });
        input.setOnEditorActionListener(new TextView.OnEditorActionListener() {
            @Override
            public boolean onEditorAction(TextView v, int actionId, android.view.KeyEvent event) {
                onSend();
                return true;
            }
        });

        // The keyboard question, measured rather than argued: if the root view
        // gets shorter when the keyboard opens, the window resized and the
        // input sits above the keyboard. If it does not, the keyboard is
        // covering the input and this interface fails the test.
        root.getViewTreeObserver().addOnGlobalLayoutListener(new ViewTreeObserver.OnGlobalLayoutListener() {
            @Override
            public void onGlobalLayout() {
                int h = root.getHeight();
                if (lastHeight > 0 && Math.abs(h - lastHeight) > 100) {
                    String what = h < lastHeight ? "resized the window by " + (lastHeight - h) + " px" : "closed, window back to " + h + " px";
                    status.setText("keyboard " + what);
                }
                lastHeight = h;
            }
        });

        log.addView(line("Tap the box and open the keyboard. The yellow line should change when it does.", 12, Color.GRAY));
        // A self test that runs before anyone types, so the screen shows the
        // round trip even if the keyboard never opens.
        selfTest("എന്റെ ഫോണിൽ എല്ലാം ഓടണം");
        selfTest("كل شيء يعمل على الهاتف");
    }

    private void selfTest(String sample) {
        String back = roundTrip(sample);
        boolean same = sample.equals(back);
        log.addView(line("self test: " + (same ? "identical" : "DIFFERS") + ", " + sample.codePointCount(0, sample.length()) + " code points in, " + (back == null ? 0 : back.codePointCount(0, back.length())) + " out", 12, same ? Color.rgb(120, 220, 120) : Color.RED));
    }

    private void onSend() {
        String in = input.getText().toString();
        if (in.isEmpty()) {
            return;
        }
        int before = in.codePointCount(0, in.length());
        String back = roundTrip(in);
        boolean same = in.equals(back);
        int after = back == null ? -1 : back.codePointCount(0, back.length());
        log.addView(line("you: " + in, 16, Color.WHITE));
        log.addView(line((same ? "round trip identical" : "ROUND TRIP DIFFERS") + ", code points " + before + " -> " + after, 12, same ? Color.rgb(120, 220, 120) : Color.RED));
        input.setText("");
    }

    private TextView line(String text, int size, int colour) {
        TextView v = new TextView(this);
        v.setText(text);
        v.setTextSize(size);
        v.setTextColor(colour);
        v.setPadding(0, 6, 0, 6);
        return v;
    }
}
