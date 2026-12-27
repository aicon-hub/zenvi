package app.zenvi.views;

// The interface question, asked with the smallest possible app: plain Android
// views, no AndroidX, no Google services, nothing beyond the OS.
//
// Version 0.1.1 answers two faults the first version left to guesswork.
// 1. The text in the box was drawn in the theme's near-black on a dark
//    background, so what he typed was almost invisible. Colours are explicit now.
// 2. Nothing said what had actually arrived in the box, so a rendering fault and
//    an input fault looked the same. The code points are printed under it, and
//    the same string is mirrored into a plain TextView, so the two widgets can be
//    compared on one screen.
//
// The keyboard line is always present and says whether the input method is up,
// measured from the window insets rather than guessed from a height change.

import android.app.Activity;
import android.content.Context;
import android.graphics.Color;
import android.os.Build;
import android.os.Bundle;
import android.text.Editable;
import android.text.TextWatcher;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.ViewTreeObserver;
import android.view.WindowInsets;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

public class MainActivity extends Activity {
    static {
        System.loadLibrary("zenvi_views");
    }

    private static native String roundTrip(String text);

    private LinearLayout log;
    private TextView status;
    private TextView mirror;
    private TextView codepoints;
    private EditText input;
    private int lastHeight = -1;
    private int lastInset = -1;

    @Override
    protected void onCreate(Bundle saved) {
        // A dark theme from the platform, so text and backgrounds come from one
        // place instead of the default light theme under a dark background.
        setTheme(android.R.style.Theme_DeviceDefault);
        super.onCreate(saved);

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(Color.rgb(18, 18, 18));
        root.setPadding(28, 28, 28, 28);

        root.addView(line("Zenvi interface test 0.1.1", 16, Color.WHITE));
        root.addView(line("Android " + Build.VERSION.RELEASE + " (API " + Build.VERSION.SDK_INT + "), " + Build.MODEL, 12, Color.LTGRAY));

        status = line("keyboard: not measured yet", 13, Color.rgb(240, 220, 120));
        root.addView(status);

        ScrollView scroll = new ScrollView(this);
        log = new LinearLayout(this);
        log.setOrientation(LinearLayout.VERTICAL);
        scroll.addView(log);
        root.addView(scroll, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));

        String malayalam = roundTrip("എന്റെ ഫോണിൽ എല്ലാം ഓടണം, ഒരു അക്ഷരവും നഷ്ടപ്പെടരുത്.");
        root.addView(line(malayalam == null ? "(the core returned nothing for the Malayalam sample)" : malayalam, 19, Color.WHITE));
        String arabicText = roundTrip("العربية: كل شيء يعمل على الهاتف");
        TextView arabic = line(arabicText == null ? "(the core returned nothing for the Arabic sample)" : arabicText, 19, Color.WHITE);
        arabic.setTextDirection(View.TEXT_DIRECTION_RTL);
        arabic.setGravity(Gravity.END);
        root.addView(arabic);

        // What arrived, in numbers, so an input fault and a rendering fault can
        // be told apart without anyone describing a shape.
        codepoints = line("box: empty", 12, Color.rgb(150, 220, 150));
        root.addView(codepoints);
        mirror = line("mirror: empty", 19, Color.WHITE);
        root.addView(mirror);

        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);
        input = new EditText(this);
        input.setHint("Type here");
        input.setTextColor(Color.WHITE);
        input.setHintTextColor(Color.GRAY);
        input.setBackgroundColor(Color.rgb(40, 40, 40));
        input.setSingleLine(true);
        input.setImeOptions(EditorInfo.IME_ACTION_SEND);
        row.addView(input, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        Button send = new Button(this);
        send.setText("Send");
        row.addView(send);
        root.addView(row);

        Button keyboard = new Button(this);
        keyboard.setText("Show the keyboard");
        root.addView(keyboard);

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
        keyboard.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                input.requestFocus();
                InputMethodManager imm = (InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);
                if (imm != null) {
                    imm.showSoftInput(input, InputMethodManager.SHOW_IMPLICIT);
                }
                measure("asked for the keyboard");
            }
        });

        input.addTextChangedListener(new TextWatcher() {
            @Override
            public void beforeTextChanged(CharSequence s, int a, int b, int c) {
            }

            @Override
            public void onTextChanged(CharSequence s, int a, int b, int c) {
            }

            @Override
            public void afterTextChanged(Editable s) {
                describe(s.toString());
            }
        });

        root.getViewTreeObserver().addOnGlobalLayoutListener(new ViewTreeObserver.OnGlobalLayoutListener() {
            @Override
            public void onGlobalLayout() {
                measure("layout changed");
            }
        });

        describe("");
        selfTest("എന്റെ ഫോണിൽ എല്ലാം ഓടണം");
        selfTest("كل شيء يعمل على الهاتف");
    }

    /// Reports the keyboard state from the window insets, and the root height
    /// with the last change. Both, because either alone can be misleading.
    private void measure(String why) {
        View root = findViewById(android.R.id.content);
        int h = root == null ? 0 : root.getHeight();
        int inset = -1;
        try {
            WindowInsets insets = root == null ? null : root.getRootWindowInsets();
            if (insets != null) {
                if (Build.VERSION.SDK_INT >= 30) {
                    inset = insets.getInsets(WindowInsets.Type.ime()).bottom;
                } else {
                    inset = insets.getSystemWindowInsetBottom();
                }
            }
        } catch (Throwable ignored) {
        }
        String up = inset > 100 ? "up" : "down";
        String change = "";
        if (lastHeight > 0 && h != lastHeight) {
            change = ", height " + lastHeight + " -> " + h + (h < lastHeight ? " (resized)" : " (grew back)");
        }
        if (lastInset >= 0 && inset != lastInset) {
            change += ", inset " + lastInset + " -> " + inset;
        }
        status.setText("keyboard: " + up + ", inset bottom " + inset + " px, height " + h + change + " [" + why + "]");
        lastHeight = h;
        lastInset = inset;
    }

    /// Prints what is actually in the box: the code points and which script they
    /// belong to. If he typed Malayalam and these are U+0D00 to U+0D7F, the text
    /// arrived and any fault is in drawing it. If they are anything else, the
    /// fault is in what the keyboard sent.
    private void describe(String text) {
        StringBuilder hex = new StringBuilder();
        String script = "empty";
        int shown = 0;
        for (int i = 0; i < text.length() && shown < 16; ) {
            int cp = text.codePointAt(i);
            i += Character.charCount(cp);
            if (hex.length() > 0) {
                hex.append(' ');
            }
            hex.append(String.format("U+%04X", cp));
            shown++;
            if (script.equals("empty")) {
                script = scriptOf(cp);
            }
        }
        int total = text.codePointCount(0, text.length());
        codepoints.setText("box: " + total + " code points, " + script + ": " + (hex.length() == 0 ? "nothing yet" : hex.toString()));
        mirror.setText("mirror: " + (text.isEmpty() ? "empty" : text));
    }

    private String scriptOf(int cp) {
        if (cp >= 0x0D00 && cp <= 0x0D7F) return "Malayalam";
        if (cp >= 0x0600 && cp <= 0x06FF) return "Arabic";
        if (cp >= 0x0041 && cp <= 0x024F) return "Latin";
        if (cp >= 0x1200 && cp <= 0x137F) return "Ethiopic";
        if (cp >= 0x0900 && cp <= 0x097F) return "Devanagari";
        if (cp < 0x0080) return "ASCII";
        return "other script";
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
        log.addView(line("you: " + in, 17, Color.WHITE));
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
