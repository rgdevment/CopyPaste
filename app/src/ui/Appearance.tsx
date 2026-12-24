import { type CSSProperties, useState } from "react";
import {
  BUBBLE_COLORS,
  BUBBLE_CORNERS,
  BUBBLE_INKS,
  BUBBLE_SIZES,
  BUBBLE_TEXTS,
  bubbleShapeOf,
  bubbleShapes,
  type Choices,
  DENSITIES,
  type Density,
  type Kept,
  type Look,
  onMac,
  PANEL_SIZES,
  PLAIN_LOOK,
  SHUT_LINES,
  SIZES,
  type TextSize,
  THUMB_QUALITIES,
  type ThumbQuality,
  ZOOM,
} from "../core";
import { t } from "../locales";
import { MODES, owns, type Painted, type Sheet, withoutAccent, wornOf } from "../tokens";
import { Band, Card, Knob, Line, Segments } from "./Bits";
import FontPicker from "./FontPicker";
import Tokens from "./Tokens";

const LOOKS: Look[] = ["system", "light", "dark"];

const LOOK_SAYS = { system: "lookTheirs", light: "lookLight", dark: "lookDark" } as const;

const THUMBS_SAID = {
  low: "thumbsLow",
  medium: "thumbsMedium",
  high: "thumbsHigh",
} as const satisfies Record<ThumbQuality, string>;

const SIZE_SAYS = {
  small: "sizeSmall",
  normal: "sizeNormal",
  large: "sizeLarge",
  larger: "sizeLarger",
} as const;

const ACCENT_SAYS: Record<string, Parameters<typeof t>[0]> = {
  indigo: "accentIndigo",
  blue: "accentBlue",
  teal: "accentTeal",
  green: "accentGreen",
  amber: "accentAmber",
  rose: "accentRose",
};

export function accentSaid(id: string, first: boolean): string {
  const said = ACCENT_SAYS[id] ? t(ACCENT_SAYS[id]) : id;
  return first ? `${said} · ${t("byDefault")}` : said;
}

const DENSITY_SAYS = {
  compact: "densityCompact",
  normal: "densityNormal",
  comfortable: "densityComfortable",
  list: "densityList",
} as const;

const BUBBLE_COLOR_SAYS = {
  note: "bubbleNote",
  panel: "bubblePanel",
  indigo: "bubbleIndigo",
  mint: "bubbleMint",
} as const;

const BUBBLE_SHAPE_SAYS = {
  straight: "bubbleStraight",
  rounded: "bubbleRounded",
  pointed: "bubblePointed",
} as const;

const BUBBLE_SIZE_SAYS = {
  small: "bubbleSmall",
  medium: "bubbleMedium",
  large: "bubbleLarge",
} as const;

const PANEL_SAYS = {
  normal: "panelNormal",
  large: "panelLarge",
  tall: "panelTall",
} as const;

export function systemSaid(choices: Choices): string {
  return `${t("fontSystem")} (${choices.text.label}) · ${t("byDefault")}`;
}

export default function Appearance({
  kept,
  change,
  choices,
}: {
  kept: Kept;
  change: (what: Partial<Kept>) => Promise<void>;
  choices: Choices | null;
}) {
  const size = kept["text-size"] ?? "normal";
  const density = kept.density ?? "normal";
  const accent = kept.accent ?? "indigo";
  const panelSize = kept["panel-size"] ?? "normal";
  const contrast = kept["high-contrast"] ?? false;
  const bubble = bubbles(kept);
  const bubbleColor = kept["bubble-color"] ?? "panel";
  const [painting, setPainting] = useState(() => owns(kept));

  return (
    <>
      <h1>{t("railLook")}</h1>

      <div className="look">
        <div className="first">
          <Card says={t("bandTheme")}>
            <Line says={t("look")}>
              <Segments
                name="theme"
                says={t("look")}
                all={LOOKS}
                chosen={kept.theme}
                label={(one) => t(LOOK_SAYS[one])}
                pick={(one) => change({ theme: one })}
              />
            </Line>

            <Line says={t("accent")}>
              <div className="swatches" role="radiogroup" aria-label={t("accent")}>
                {(choices?.accents ?? []).map((one, at) => (
                  <label
                    key={one.id}
                    className="swatch"
                    style={{ "--light": one.light, "--dark": one.dark } as CSSProperties}
                  >
                    <input
                      type="radio"
                      name="accent"
                      value={one.id}
                      checked={accent === one.id}
                      tabIndex={accent === one.id ? 0 : -1}
                      aria-label={accentSaid(one.id, at === 0)}
                      onChange={() => change({ accent: one.id, colors: withoutAccent(kept) })}
                    />
                  </label>
                ))}
              </div>
            </Line>

            <Line says={t("contrast")} why={t("contrastWhy")}>
              <Knob
                on={contrast}
                says={t("contrast")}
                onPress={() => void change({ "high-contrast": !contrast })}
              />
            </Line>

            <Line says={t("colors")}>
              <button
                type="button"
                className="mild"
                aria-expanded={painting}
                onClick={() => setPainting(!painting)}
              >
                {t("colorsOpen")}
              </button>
            </Line>

            {painting && (
              <div className="unfolded">
                <p className="note" id="colors-why">
                  {t("colorsWhy")}
                </p>
                <Tokens
                  kept={kept}
                  choices={choices}
                  change={change}
                  aria-describedby="colors-why"
                />
              </div>
            )}
          </Card>

          <Card says={t("bandText")}>
            <Line says={t("size")}>
              <Segments
                name="text-size"
                says={t("size")}
                all={SIZES}
                chosen={size}
                label={(one) => t(SIZE_SAYS[one])}
                pick={(one) => change({ "text-size": one })}
              />
            </Line>

            {choices && (
              <Line says={t("font")} why={t("fontWhy")}>
                <FontPicker
                  says={t("font")}
                  first={systemSaid(choices)}
                  others={choices.texts}
                  chosen={kept.font ?? null}
                  pick={(id) => change({ font: id })}
                />
              </Line>
            )}

            {choices && (
              <Line says={t("codeFont")}>
                <FontPicker
                  says={t("codeFont")}
                  first={`${choices.code.label} · ${t("byDefault")}`}
                  others={choices.codes}
                  chosen={kept["code-font"] ?? null}
                  pick={(id) => change({ "code-font": id })}
                />
              </Line>
            )}
          </Card>

          <Card says={t("bandPanel")}>
            <Line says={t("panelSize")} why={t("panelSizeWhy")}>
              <Segments
                name="panel-size"
                says={t("panelSize")}
                all={PANEL_SIZES}
                chosen={panelSize}
                label={(one) => t(PANEL_SAYS[one])}
                pick={(one) => change({ "panel-size": one })}
              />
            </Line>

            <Line says={t("density")}>
              <Segments
                name="density"
                says={t("density")}
                all={DENSITIES}
                chosen={density}
                label={(one) => t(DENSITY_SAYS[one])}
                pick={(one) => change({ density: one })}
              />
            </Line>

            <Line says={t("thumbs")} why={t("thumbsWhy")}>
              <select
                aria-label={t("thumbs")}
                value={kept["thumb-quality"] ?? "medium"}
                onChange={(event) =>
                  change({ "thumb-quality": event.target.value as ThumbQuality })
                }
              >
                {THUMB_QUALITIES.map((one) => (
                  <option key={one} value={one}>
                    {t(THUMBS_SAID[one])}
                  </option>
                ))}
              </select>
            </Line>
          </Card>

          <Card says={t("bandBubble")}>
            <Line says={t("bubble")} why={t("bubbleWhy")}>
              <Knob
                on={bubble}
                says={t("bubble")}
                onPress={() => void change({ bubble: !bubble })}
              />
            </Line>

            {bubble && (
              <>
                <Line says={t("bubbleColorRow")}>
                  <div className="swatches" role="radiogroup" aria-label={t("bubbleColor")}>
                    {BUBBLE_COLORS.map((one, at) => (
                      <label
                        key={one.id}
                        className="swatch"
                        style={{ "--light": one.light, "--dark": one.dark } as CSSProperties}
                      >
                        <input
                          type="radio"
                          name="bubble-color"
                          value={one.id}
                          checked={bubbleColor === one.id}
                          tabIndex={bubbleColor === one.id ? 0 : -1}
                          aria-label={
                            at === 0
                              ? `${t(BUBBLE_COLOR_SAYS[one.id])} · ${t("byDefault")}`
                              : t(BUBBLE_COLOR_SAYS[one.id])
                          }
                          onChange={() => change({ "bubble-color": one.id })}
                        />
                      </label>
                    ))}
                  </div>
                </Line>

                <Line says={t("bubbleShapeRow")}>
                  <Segments
                    name="bubble-shape"
                    says={t("bubbleShape")}
                    all={bubbleShapes()}
                    chosen={bubbleShapeOf(kept)}
                    label={(one) => t(BUBBLE_SHAPE_SAYS[one])}
                    pick={(one) => change({ "bubble-shape": one })}
                  />
                </Line>

                <Line says={t("bubbleSizeRow")}>
                  <Segments
                    name="bubble-size"
                    says={t("bubbleSize")}
                    all={BUBBLE_SIZES}
                    chosen={kept["bubble-size"] ?? "medium"}
                    label={(one) => t(BUBBLE_SIZE_SAYS[one])}
                    pick={(one) => change({ "bubble-size": one })}
                  />
                </Line>
              </>
            )}
          </Card>

          <div className="look-reset">
            <button type="button" className="mild" onClick={() => void change(PLAIN_LOOK)}>
              {t("lookReset")}
            </button>
          </div>
        </div>

        <Preview kept={kept} choices={choices} />
      </div>
    </>
  );
}

function sheetIn(name: string, rim: string, sheet: Sheet): Record<string, string> {
  const [top, mid, low] = sheet.rim;
  return {
    [`${name}-top`]: sheet.top,
    [`${rim}-top`]: top,
    [`${rim}-mid`]: mid,
    [`${rim}-low`]: low,
  };
}

function surfacesOf(worn: Painted): Record<string, string> {
  return {
    background: worn.background,
    title: worn.title,
    card: worn.card,
    tile: worn.tile,
    border: worn.border,
    edge: worn.fieldBorder,
    placeholder: worn.placeholder,
    text: worn.text,
    muted: worn.muted,
    "hue-text": worn.hueText,
    "hue-code": worn.hueCode,
    "lit-text": worn.lit.text,
    "lit-muted": worn.lit.muted,
    "lit-hue-text": worn.lit.hueText,
    under: worn.under,
    "card-low": worn.sheet.low,
    ...sheetIn("card", "rim", worn.sheet),
    ...sheetIn("lit", "lit-rim", worn.litSheet),
  };
}

export function previewStyle(kept: Kept, choices: Choices | null): CSSProperties {
  const size: TextSize = kept["text-size"] ?? "normal";
  const density: Density = kept.density ?? "normal";
  const font = choices?.texts.find((one) => one.id === kept.font) ?? choices?.text;
  const code = choices?.codes.find((one) => one.id === kept["code-font"]) ?? choices?.code;
  const style: Record<string, string | number | undefined> = {
    "--zoom": ZOOM[size],
    "--lines": SHUT_LINES[density],
    "--look-font": font?.css,
    "--look-mono": code?.css,
  };
  for (const mode of MODES) {
    const worn = wornOf(kept, choices, mode);
    const plain = surfacesOf(wornOf({ ...kept, accent: "indigo", colors: null }, choices, mode));
    style[`--${mode}`] = worn.accent;
    style[`--${mode}-selected`] = worn.highlight;
    style[`--${mode}-focused-edge`] = worn.focusedEdge;
    for (const [name, value] of Object.entries(surfacesOf(worn))) {
      if (value !== plain[name]) style[`--${mode}-${name}`] = value;
    }
  }
  return style as CSSProperties;
}

function bubbles(kept: Kept): boolean {
  return kept.bubble ?? !onMac();
}

function PreviewBubble({ kept }: { kept: Kept }) {
  const color = BUBBLE_COLORS.find((one) => one.id === kept["bubble-color"]) ?? BUBBLE_COLORS[0];
  const shape = bubbleShapeOf(kept);
  const { font, width } = BUBBLE_TEXTS[kept["bubble-size"] ?? "medium"];
  const { body, hue, edge } = BUBBLE_INKS[color.id];
  const style = {
    "--b-paper": color.light,
    "--b-body": body,
    "--b-hue": hue,
    "--b-edge": edge,
    "--b-corner": `${BUBBLE_CORNERS[shape]}px`,
    "--b-size": `${font}px`,
    "--b-share": width / BUBBLE_TEXTS.large.width,
  } as CSSProperties;
  const worn = ["mock-bubble", shape === "pointed" && "pointed", kept["high-contrast"] && "strong"];
  return (
    <div className={worn.filter(Boolean).join(" ")} style={style} aria-hidden>
      <div className="mock-bubble-head">
        <i />
        {t("previewBubble")}
      </div>
      <p>{t("previewText")}</p>
    </div>
  );
}

function Preview({ kept, choices }: { kept: Kept; choices: Choices | null }) {
  const density = kept.density ?? "normal";
  const lines = SHUT_LINES[density];
  const strong = kept["high-contrast"] ?? false;
  const large = ZOOM[kept["text-size"] ?? "normal"] > 1;
  return (
    <figure
      className={large ? "preview large" : "preview"}
      aria-label={t("preview")}
      style={previewStyle(kept, choices)}
    >
      <Band says={t("preview")} />
      <div className={strong ? "mock strong" : "mock"}>
        <div className="mock-search">{t("previewSearch")}</div>
        <div className="mock-chips">
          <span className="mock-chip">
            <i className="dot text" />
            {t("previewKind")} <small>37</small>
          </span>
          <span className="mock-chip">
            <i className="dot code" />
            {t("previewCode")} <small>4</small>
          </span>
        </div>
        <div className="mock-day">{t("previewToday")}</div>
        {density === "list" ? <PreviewRows /> : null}
        <div className="mock-card" hidden={density === "list"}>
          <div className="mock-head">
            <b className="code">{t("previewCode")}</b>
            <span>· Terminal</span>
            <em>{t("previewAge", { minutes: 2 })}</em>
          </div>
          <code>{lines > 1 ? `${t("previewCommit")}\ngit push` : t("previewCommit")}</code>
        </div>
        <div className="mock-card lit" hidden={density === "list"}>
          <div className="mock-head">
            <b className="text">{t("previewKind")}</b>
            <span>· {t("previewNotes")}</span>
          </div>
          <p>{t("previewText")}</p>
        </div>
      </div>
      {bubbles(kept) && <PreviewBubble kept={kept} />}
    </figure>
  );
}

function PreviewRows() {
  const rows = [
    { kind: "code", said: t("previewCommit"), minutes: 2 },
    { kind: "text", said: t("previewText"), minutes: 4 },
    { kind: "code", said: "git push", minutes: 9 },
    { kind: "text", said: t("previewText"), minutes: 15 },
  ];
  return (
    <>
      {rows.map((row, at) => (
        <div key={row.minutes} className={at === rows.length - 1 ? "mock-row lit" : "mock-row"}>
          <i className={`dot ${row.kind}`} />
          <span className={row.kind === "code" ? "mono" : undefined}>{row.said}</span>
          <em>{t("previewAge", { minutes: row.minutes })}</em>
        </div>
      ))}
    </>
  );
}
