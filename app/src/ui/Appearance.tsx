import type { CSSProperties } from "react";
import {
  BUBBLE_COLORS,
  BUBBLE_SHAPES,
  BUBBLE_SIZES,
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
  ZOOM,
} from "../core";
import { t } from "../locales";
import { huesOn, MODES, ownOf, withoutAccent, wornOf } from "../tokens";
import { Band, Knob, Line, Segments } from "./Bits";
import FontPicker from "./FontPicker";
import Tokens from "./Tokens";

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
  const bubble = kept.bubble ?? !onMac();
  const bubbleColor = kept["bubble-color"] ?? "panel";

  return (
    <>
      <h1>{t("railLook")}</h1>

      <Preview kept={kept} choices={choices} />

      <Band says={t("bandTheme")} />

      <Line says={t("look")} why={t("lookWhy")}>
        <select
          aria-label={t("look")}
          value={kept.theme}
          onChange={(event) => change({ theme: event.target.value as Look })}
        >
          <option value="system">{t("lookTheirs")}</option>
          <option value="light">{t("lookLight")}</option>
          <option value="dark">{t("lookDark")}</option>
        </select>
      </Line>

      <Line says={t("accent")} why={t("accentWhy")}>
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

      <Line says={t("colors")} why={t("colorsWhy")} stacked>
        <Tokens kept={kept} choices={choices} change={change} />
      </Line>

      <Band says={t("bandText")} />

      <Line says={t("size")} why={t("sizeWhy")}>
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
        <Line says={t("codeFont")} why={t("codeFontWhy")}>
          <FontPicker
            says={t("codeFont")}
            first={`${choices.code.label} · ${t("byDefault")}`}
            others={choices.codes}
            chosen={kept["code-font"] ?? null}
            pick={(id) => change({ "code-font": id })}
          />
        </Line>
      )}

      <Band says={t("bandPanel")} />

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

      <Line says={t("density")} why={t("densityWhy")}>
        <Segments
          name="density"
          says={t("density")}
          all={DENSITIES}
          chosen={density}
          label={(one) => t(DENSITY_SAYS[one])}
          pick={(one) => change({ density: one })}
        />
      </Line>

      <Band says={t("bandBubble")} />

      <Line says={t("bubble")} why={t("bubbleWhy")}>
        <Knob on={bubble} says={t("bubble")} onPress={() => void change({ bubble: !bubble })} />
      </Line>

      {bubble && (
        <>
          <Line says={t("bubbleColor")} why={t("bubbleColorWhy")}>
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

          <Line says={t("bubbleShape")} why={t("bubbleShapeWhy")}>
            <Segments
              name="bubble-shape"
              says={t("bubbleShape")}
              all={BUBBLE_SHAPES}
              chosen={kept["bubble-shape"] ?? "pointed"}
              label={(one) => t(BUBBLE_SHAPE_SAYS[one])}
              pick={(one) => change({ "bubble-shape": one })}
            />
          </Line>

          <Line says={t("bubbleSize")} why={t("bubbleSizeWhy")}>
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

      <div className="look-reset">
        <button type="button" className="mild" onClick={() => void change(PLAIN_LOOK)}>
          {t("lookReset")}
        </button>
      </div>
    </>
  );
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
    const own = kept["high-contrast"] ? {} : ownOf(kept, mode);
    style[`--${mode}`] = worn.accent;
    style[`--${mode}-selected`] = worn.highlight;
    const hues = huesOn(worn);
    style[`--${mode}-hue-text`] = hues.text;
    style[`--${mode}-hue-code`] = hues.code;
    const surfaces = {
      background: own.background && worn.background,
      card: own.card && worn.card,
      tile: own.card && worn.tile,
      text: own.text && worn.text,
      muted: own.text && worn.muted,
      placeholder: own.text && worn.placeholder,
      border: own.border && worn.border,
    };
    for (const [name, value] of Object.entries(surfaces)) {
      if (value) style[`--${mode}-${name}`] = value;
    }
  }
  return style as CSSProperties;
}

function Preview({ kept, choices }: { kept: Kept; choices: Choices | null }) {
  const density = kept.density ?? "normal";
  const lines = SHUT_LINES[density];
  const strong = kept["high-contrast"] ?? false;
  return (
    <figure className="preview" aria-label={t("preview")} style={previewStyle(kept, choices)}>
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
        <div className="mock-card lit" hidden={density === "list"}>
          <div className="mock-head">
            <b className="text">{t("previewKind")}</b>
            <span>· Notas</span>
          </div>
          <p>{t("previewText")}</p>
        </div>
        <div className="mock-card" hidden={density === "list"}>
          <div className="mock-head">
            <b className="code">{t("previewCode")}</b>
            <span>· Terminal</span>
            <em>{t("previewAge")}</em>
          </div>
          <code>{lines > 1 ? 'git commit -m "listo"\ngit push' : 'git commit -m "listo"'}</code>
        </div>
      </div>
    </figure>
  );
}

function PreviewRows() {
  const rows = [
    { kind: "text", said: t("previewText"), age: t("previewAge") },
    { kind: "code", said: 'git commit -m "listo"', age: "4 min" },
    { kind: "text", said: t("previewText"), age: "9 min" },
    { kind: "code", said: "git push", age: "15 min" },
  ];
  return (
    <>
      {rows.map((row, at) => (
        <div key={row.age} className={at === 0 ? "mock-row lit" : "mock-row"}>
          <i className={`dot ${row.kind}`} />
          <span className={row.kind === "code" ? "mono" : undefined}>{row.said}</span>
          <em>{row.age}</em>
        </div>
      ))}
    </>
  );
}
