package fr.pvpclient.module.impl;

import com.google.common.collect.Lists;
import fr.pvpclient.module.HudModule;
import fr.pvpclient.module.settings.BooleanSetting;
import fr.pvpclient.module.settings.NumberSetting;
import fr.pvpclient.util.RenderUtil;
import net.minecraft.scoreboard.Score;
import net.minecraft.scoreboard.ScoreObjective;
import net.minecraft.scoreboard.ScorePlayerTeam;
import net.minecraft.scoreboard.Scoreboard;
import net.minecraft.util.EnumChatFormatting;

import java.util.ArrayList;
import java.util.Collection;
import java.util.List;

/**
 * Scoreboard (sidebar) deplacable. Quand ce mod est active, le scoreboard
 * de Minecraft est cache (MixinGuiIngame) et c'est celui-ci qui est dessine.
 */
public class Sidebar extends HudModule {
    private final BooleanSetting hide;
    private final BooleanSetting hideNumbers;
    private final BooleanSetting background;
    private final NumberSetting opacity;

    private int lastWidth = 80;
    private int lastHeight = 50;

    public Sidebar() {
        super("Sidebar", "Deplace ou cache le scoreboard, et enleve les chiffres rouges.", true, 0.82F, 0.35F);
        hide = add(new BooleanSetting("hide", "Cacher le scoreboard", false));
        hideNumbers = add(new BooleanSetting("hideNumbers", "Cacher les chiffres rouges", true));
        background = add(new BooleanSetting("background", "Fond noir", true));
        opacity = add(new NumberSetting("opacity", "Opacite du fond (%)", 31, 0, 100, 1));
    }

    private ScoreObjective getObjective() {
        if (mc.theWorld == null || mc.thePlayer == null) {
            return null;
        }
        Scoreboard scoreboard = mc.theWorld.getScoreboard();
        ScoreObjective objective = null;
        ScorePlayerTeam team = scoreboard.getPlayersTeam(mc.thePlayer.getName());
        if (team != null) {
            int slot = team.getChatFormat().getColorIndex();
            if (slot >= 0) {
                objective = scoreboard.getObjectiveInDisplaySlot(3 + slot);
            }
        }
        return objective != null ? objective : scoreboard.getObjectiveInDisplaySlot(1);
    }

    @Override
    public boolean shouldRender() {
        return !hide.get() && getObjective() != null;
    }

    @Override
    public int getWidth() {
        return lastWidth;
    }

    @Override
    public int getHeight() {
        return lastHeight;
    }

    @Override
    public void render(boolean preview) {
        ScoreObjective objective = getObjective();
        String title;
        List<String> names = new ArrayList<String>();
        List<String> points = new ArrayList<String>();

        if (objective != null) {
            Scoreboard scoreboard = objective.getScoreboard();
            Collection<Score> all = scoreboard.getSortedScores(objective);
            List<Score> scores = new ArrayList<Score>();
            for (Score s : all) {
                if (s.getPlayerName() != null && !s.getPlayerName().startsWith("#")) {
                    scores.add(s);
                }
            }
            if (scores.size() > 15) {
                scores = new ArrayList<Score>(scores.subList(scores.size() - 15, scores.size()));
            }
            // du haut vers le bas : le plus grand score en premier
            for (Score s : Lists.reverse(scores)) {
                ScorePlayerTeam team = scoreboard.getPlayersTeam(s.getPlayerName());
                names.add(ScorePlayerTeam.formatPlayerName(team, s.getPlayerName()));
                points.add(EnumChatFormatting.RED + "" + s.getScorePoints());
            }
            title = objective.getDisplayName();
        } else if (preview) {
            title = EnumChatFormatting.YELLOW + "" + EnumChatFormatting.BOLD + "SCOREBOARD";
            for (int i = 0; i < 5; i++) {
                names.add("Ligne " + (i + 1));
                points.add(EnumChatFormatting.RED + "" + (5 - i));
            }
        } else {
            return;
        }

        int fh = mc.fontRendererObj.FONT_HEIGHT;
        int width = mc.fontRendererObj.getStringWidth(title);
        for (int i = 0; i < names.size(); i++) {
            String line = hideNumbers.get() ? names.get(i) : names.get(i) + ": " + points.get(i);
            width = Math.max(width, mc.fontRendererObj.getStringWidth(line));
        }
        width += 4;
        int height = (names.size() + 1) * fh + 1;
        lastWidth = width;
        lastHeight = height;

        if (background.get()) {
            int bg = backgroundColor(opacity);
            RenderUtil.rect(0, 0, width, fh + 1, bg);
            RenderUtil.rect(0, 0, width, fh + 1, 0x10000000); // titre un peu plus fonce
            RenderUtil.rect(0, fh + 1, width, height, bg);
        }
        mc.fontRendererObj.drawString(title, width / 2 - mc.fontRendererObj.getStringWidth(title) / 2, 1, 0xFFFFFFFF);
        for (int i = 0; i < names.size(); i++) {
            int y = (i + 1) * fh + 1;
            mc.fontRendererObj.drawString(names.get(i), 2, y, 0xFFFFFFFF);
            if (!hideNumbers.get()) {
                String p = points.get(i);
                mc.fontRendererObj.drawString(p, width - 2 - mc.fontRendererObj.getStringWidth(p), y, 0xFFFFFFFF);
            }
        }
    }
}
