package fr.pvpclient.module.impl;

import fr.pvpclient.module.TextHudModule;
import fr.pvpclient.module.settings.BooleanSetting;
import fr.pvpclient.module.settings.TextSetting;

import java.util.ArrayDeque;
import java.util.Deque;

/** Affiche le nombre de clics par seconde. */
public class CpsDisplay extends TextHudModule {
    private final Deque<Long> left = new ArrayDeque<Long>();
    private final Deque<Long> right = new ArrayDeque<Long>();

    private final TextSetting prefix;
    private final BooleanSetting showRight;

    public CpsDisplay() {
        super("CPS", "Affiche tes clics par seconde.", true, 0.005F, 0.06F);
        prefix = add(new TextSetting("prefix", "Texte avant", "CPS: "));
        showRight = add(new BooleanSetting("showRight", "Afficher le clic droit", true));
    }

    public void onClick(int button) {
        long now = System.currentTimeMillis();
        if (button == 0) {
            left.addLast(now);
        } else if (button == 1) {
            right.addLast(now);
        }
    }

    private static int count(Deque<Long> clicks) {
        long limit = System.currentTimeMillis() - 1000L;
        while (!clicks.isEmpty() && clicks.peekFirst() < limit) {
            clicks.pollFirst();
        }
        return clicks.size();
    }

    @Override
    protected String getText(boolean preview) {
        String text = prefix.formatted() + count(left);
        if (showRight.get()) {
            text += " | " + count(right);
        }
        return text;
    }
}
