const blank = (text) => text.replace(/[^\n]/g, " ");

export const uncomment = (text) =>
  text.replace(/"(?:\\.|[^"\\\n])*"|`(?:\\.|[^`\\])*`|(?<=[=(,:?[{&|]\s*)'(?:\\.|[^'\\\n])*'|\/\*[\s\S]*?\*\/|(?<![:\w])\/\/[^\n]*/g, (said) => (said[0] === "/" ? blank(said) : said));

const masked = (text) => text.replace(/"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])*'/g, (said) => `"${blank(said.slice(1, -1))}"`);

const CLOSES = { "(": ")", "[": "]", "{": "}" };

function closing(mask, from) {
  const waits = [];
  for (let at = from; at < mask.length; at += 1) {
    if (CLOSES[mask[at]]) waits.push(CLOSES[mask[at]]);
    else if (mask[at] === waits.at(-1)) {
      waits.pop();
      if (waits.length === 0) return at;
    }
  }
  throw new Error(`a ${mask[from]} is never closed`);
}

const lineAt = (text, at) => text.slice(0, at).split("\n").length;

const squeeze = (text) => text.replace(/\s+/g, " ").trim();

export function readSlint(file, source) {
  const text = uncomment(source.replaceAll("\r\n", "\n"));
  const mask = masked(text);
  const elements = [];
  const components = new Map();

  const statement = (element, from, to) => {
    const found = /^\s*(?:(?:private|in-out|in|out)\s+)?(?:property\s*<([^>]*)>\s*)?([a-zA-Z][\w-]*)\s*(<=>|:(?!=))/.exec(mask.slice(from, to));
    if (!found) return;
    const starts = from + found[0].length;
    const said = { value: squeeze(text.slice(starts, to)), line: lineAt(text, from + found[0].search(/\S/)), type: found[1] };
    if (said.type !== undefined) element.declared.set(found[2], said);
    element.props.set(found[2], said);
  };

  const make = (type, at, parent, component, id) => {
    const made = { file, type, id, parent, component, line: lineAt(text, at), props: new Map(), declared: new Map() };
    elements.push(made);
    return made;
  };

  const body = (element, from, to) => {
    let begins = from;
    for (let at = from; at < to; at += 1) {
      if (mask[at] === "(" || mask[at] === "[") at = closing(mask, at);
      else if (mask[at] === ";") {
        statement(element, begins, at);
        begins = at + 1;
      } else if (mask[at] === "{") {
        const head = mask.slice(begins, at);
        const ends = closing(mask, at);
        const child = /(?:^\s*|:\s*)(?:([\w-]+)\s*:=\s*)?([A-Z]\w*)\s*$/.exec(head);
        const inside = child && (/^\s*(?:if|for)\b/.test(head) || child.index === 0 || /^\s*[\w-]+\s*:=/.test(head));
        if (inside) {
          body(make(child[2], begins + head.length - head.trimStart().length, element, element.component, child[1]), at + 1, ends);
          begins = ends + 1;
        } else if (/=>\s*$/.test(head) || /^\s*(?:animate|callback|(?:pure\s+|public\s+|protected\s+)*function|changed|init)\b/.test(head)) {
          begins = ends + 1;
        } else if (!/^\s*[;?:+]/.test(mask.slice(ends + 1, to))) {
          statement(element, begins, ends + 1);
          begins = ends + 1;
        }
        at = ends;
      }
    }
    statement(element, begins, to);
  };

  for (const found of mask.matchAll(/\b(component|global)\s+([\w-]+)(?:\s+inherits\s+([\w-]+))?\s*\{/g)) {
    const opens = found.index + found[0].length - 1;
    const component = { name: found[2], base: found[3], file, global: found[1] === "global" };
    component.root = make(found[3] ?? found[2], found.index, null, component, undefined);
    components.set(component.name, component);
    body(component.root, opens + 1, closing(mask, opens));
  }
  return { file, text, mask, elements, components };
}

const outerless = (text) => {
  let said = text.trim();
  while (said[0] === "(" && closing(masked(said), 0) === said.length - 1) said = said.slice(1, -1).trim();
  return said;
};

export function branches(value) {
  const said = outerless(value);
  const mask = masked(said);
  let asks = -1;
  let depth = 0;
  for (let at = 0; at < mask.length; at += 1) {
    if (CLOSES[mask[at]]) at = closing(mask, at);
    else if (mask[at] === "?") {
      if (asks < 0) asks = at;
      depth += 1;
    } else if (mask[at] === ":" && asks >= 0) {
      depth -= 1;
      if (depth === 0) {
        const when = squeeze(said.slice(0, asks));
        return [
          ...branches(said.slice(asks + 1, at)).map((one) => ({ ...one, when: [[when, true], ...one.when] })),
          ...branches(said.slice(at + 1)).map((one) => ({ ...one, when: [[when, false], ...one.when] })),
        ];
      }
    }
  }
  return [{ value: said, when: [] }];
}

export function readCss(file, source) {
  const text = source.replaceAll("\r\n", "\n").replace(/"(?:\\.|[^"\\\n])*"|\/\*[\s\S]*?\*\//g, (said) => (said[0] === '"' ? said : blank(said)));
  const mask = masked(text);
  const rules = [];
  const walk = (from, to, within) => {
    let begins = from;
    for (let at = from; at < to; at += 1) {
      if (mask[at] === ";") begins = at + 1;
      if (mask[at] !== "{") continue;
      const head = text.slice(begins, at);
      const ends = closing(mask, at);
      const starts = begins + head.length - head.trimStart().length;
      if (/^\s*@(?!font-face|page)/.test(head)) walk(at + 1, ends, [...within, squeeze(head)]);
      else if (!/^\s*@/.test(head)) rules.push(rule(squeeze(head), starts, at + 1, ends, within));
      begins = ends + 1;
      at = ends;
    }
  };
  const rule = (head, starts, from, to, within) => {
    const declared = [];
    let begins = from;
    for (let at = from; at <= to; at += 1) {
      if (at < to && mask[at] === "(") at = closing(mask, at);
      if (at < to && mask[at] !== ";") continue;
      const colon = mask.slice(begins, at).indexOf(":");
      if (colon > 0) {
        const lead = mask.slice(begins, at).search(/\S/);
        declared.push({
          name: text.slice(begins, begins + colon).trim(),
          value: squeeze(text.slice(begins + colon + 1, at)).replace(/\s*!important$/, "").replace(/\(\s+/g, "(").replace(/\s+\)/g, ")"),
          line: lineAt(text, begins + lead),
        });
      }
      begins = at + 1;
    }
    return { file, selectors: selectorsOf(head), declared, within, line: lineAt(text, starts), nests: mask.slice(from, to).includes("{") };
  };
  walk(0, text.length, []);
  return { file, text, rules };
}

export function selectorsOf(head) {
  const mask = masked(head);
  const said = [];
  let begins = 0;
  for (let at = 0; at <= mask.length; at += 1) {
    if (at < mask.length && CLOSES[mask[at]]) at = closing(mask, at);
    if (at === mask.length || mask[at] === ",") {
      said.push(squeeze(head.slice(begins, at)));
      begins = at + 1;
    }
  }
  return said;
}

export function readObjects(file, source) {
  const text = uncomment(source.replaceAll("\r\n", "\n"));
  const mask = masked(text);
  const said = new Map();
  const walk = (path, from, to, listed) => {
    let begins = from;
    let index = 0;
    for (let at = from; at <= to; at += 1) {
      if (at < to && CLOSES[mask[at]]) at = closing(mask, at);
      if (at < to && mask[at] !== ",") continue;
      const part = text.slice(begins, at);
      const named = listed ? null : /^\s*(?:"([^"]+)"|([\w$]+))\s*:/.exec(part);
      if (part.trim() !== "" && (listed || named)) {
        const lead = (named?.[0].length ?? 0) + part.slice(named?.[0].length ?? 0).search(/\S/);
        entry(`${path}.${listed ? index : (named[1] ?? named[2])}`, begins + lead, at);
      }
      index += 1;
      begins = at + 1;
    }
  };
  const entry = (path, from, to) => {
    if (mask[from] === "{" || mask[from] === "[") walk(path, from + 1, closing(mask, from), mask[from] === "[");
    else said.set(path, { value: text.slice(from, to).trim().replace(/^"|"$/g, ""), line: lineAt(text, from), at: from });
  };
  for (const found of mask.matchAll(/\bconst\s+(\w+)\s*[:=]/g)) {
    let from = found.index + found[0].length - 1;
    while (from < mask.length && mask[from] !== "=" && mask[from] !== ";") from = CLOSES[mask[from]] ? closing(mask, from) + 1 : from + 1;
    from += 1 + mask.slice(from + 1).search(/\S/);
    if (mask[from] === "{" || mask[from] === "[") entry(found[1], from, closing(mask, from) + 1);
  }
  return { file, text, said };
}

const DECLARES =
  /^(?:export\s+)?(?:default\s+)?(?:async\s+)?(?:function\s+([A-Z]\w*)|const\s+([A-Z]\w*)\s*(?::[^=\n]+)?=\s*(?:\w+\(\s*)*(?:function\b|\([^)]*\)[^=\n]*=>|\w+\s*=>))/gm;

function tagEnd(mask, from) {
  for (let at = from; at < mask.length; at += 1) {
    if (mask[at] === "{") at = closing(mask, at);
    else if (mask[at] === ">") return at;
  }
  return -1;
}

const classesIn = (attributes, mask) => {
  let said = null;
  for (let at = 0; at < attributes.length && !said; at += 1) {
    if (mask[at] === "{") at = closing(mask, at);
    else if (attributes.startsWith("className=", at)) said = /^className=(?:"([^"]*)"|\{)/.exec(attributes.slice(at));
    if (said) said.index = at;
  }
  if (!said) return [];
  const code = said[1] === undefined ? attributes.slice(said.index + said[0].length, closing(mask, said.index + said[0].length - 1)) : null;
  const quoted = [...(code ?? "").matchAll(/"([^"]*)"/g)].map((one) => one[1]);
  const plain = [...(code ?? "").matchAll(/`([^`]*)`/g)].map((one) => one[1].replace(/\$\{[^}]*\}/g, " "));
  const words = said[1] ?? [...quoted, ...plain].join(" ");
  return [...new Set(words.split(/\s+/).filter((one) => /^[a-z][\w-]*$/.test(one)))];
};

const quiet = (text) => text.replace(/"[^"\n]*"/g, (said) => `"${blank(said.slice(1, -1))}"`);

export function stylesIn(text) {
  const mask = quiet(text);
  return [...text.matchAll(/\bstyle=\{/g)].map((one) => {
    const from = one.index + one[0].length - 1;
    return { at: from, text: text.slice(from, closing(mask, from)) };
  });
}

const speech = (between) => {
  const said = between.replace(/\{\/\*[\s\S]*?\*\/\}/g, "").replace(/^[^{]*?\}|\{(?![\s\S]*\})[\s\S]*$/g, "");
  return /\{[^{}]*(?:\{[^{}]*\}[^{}]*)*\}/.test(said) || /[\p{L}\p{N}]/u.test(said.replace(/\{[\s\S]*\}/g, ""));
};

export function readJsx(file, source) {
  const text = uncomment(source.replaceAll("\r\n", "\n"));
  const mask = quiet(text);
  const starts = [...text.matchAll(DECLARES)];
  const before = /(?<![\w)\]])<([a-z][a-z0-9]*)(?=[\s/>])/.exec(mask.slice(0, starts[0]?.index ?? mask.length));
  const components = starts.map((one, index) => {
    const to = starts[index + 1]?.index ?? text.length;
    const component = { name: one[1] ?? one[2], file, line: lineAt(text, one.index), body: text.slice(one.index, to), elements: [] };
    const open = [];
    let read = one.index;
    const speaks = (upTo) => {
      const holder = open.at(-1);
      if (holder && read > holder.ends && speech(mask.slice(read, upTo))) holder.element.speaks = true;
    };
    for (const tag of mask.slice(one.index, to).matchAll(/(?:(?<![\w)\]])<|<(?=\/|(?:b|br|code|em|i|kbd|small|span|strong)\b))(\/?)([A-Za-z][\w.]*)?(?=[\s/>])/g)) {
      const at = one.index + tag.index;
      while (open.at(-1)?.single && open.at(-1).ends < at) open.pop();
      speaks(at);
      if (tag[1]) {
        open.pop();
        read = mask.indexOf(">", at) + 1;
        continue;
      }
      const ends = tagEnd(mask, at + tag[0].length);
      if (ends < 0) continue;
      read = ends + 1;
      const made = { tag: tag[2] ?? "", classes: classesIn(text.slice(at, ends), mask.slice(at, ends)), line: lineAt(text, at), parent: open.at(-1)?.element ?? null, component, attributes: text.slice(at, ends), speaks: false };
      component.elements.push(made);
      open.push({ element: made, ends, single: mask[ends - 1] === "/" });
    }
    return component;
  });
  return Object.assign(components, { outside: before && { tag: before[1], line: lineAt(text, before.index) } });
}

const hex = (digits) => `#${digits.toUpperCase().padStart(6, "0")}`;

export function readRust(file, source) {
  const text = uncomment(source.replaceAll("\r\n", "\n"));
  const said = new Map();
  const put = (name, digits, at) => said.set(name, { value: hex(digits), file, line: lineAt(text, at) });
  for (const found of text.matchAll(/\bconst (\w+): \w+ =\s*\w+ \{([^}]*)\}/g)) {
    const from = found.index + found[0].indexOf("{") + 1;
    for (const one of found[2].matchAll(/(\w+): 0x([0-9A-Fa-f]{6})\b/g)) put(`${found[1]}.${one[1]}`, one[2], from + one.index);
    for (const many of found[2].matchAll(/(\w+): \[([^\]]*)\]/g)) {
      [...many[2].matchAll(/0x([0-9A-Fa-f]{6})\b/g)].forEach((one, at) => put(`${found[1]}.${many[1]}.${at}`, one[1], from + many.index));
    }
  }
  for (const found of text.matchAll(/\bconst (\w+): \[[^\]]*\] =\s*\[([^\]]*)\]/g)) {
    const from = found.index + found[0].lastIndexOf("[") + 1;
    [...found[2].matchAll(/0x([0-9A-Fa-f]{6})\b/g)].forEach((one, at) => put(`${found[1]}.${at}`, one[1], from + one.index));
  }
  for (const found of text.matchAll(/\bconst (\w+): u32 =\s*0x([0-9A-Fa-f]{6})\b/g)) put(found[1], found[2], found.index);
  const order = [...(/\bstruct Swatch \{([^}]*)\}/.exec(text)?.[1] ?? "").matchAll(/(\w+): u32/g)].map((one) => one[1]);
  for (const way of text.matchAll(/\bfn (on_light|on_dark)\b[^{]*\{([\s\S]*?)\n    \}/g)) {
    const from = way.index + way[0].indexOf(way[2]);
    for (const arm of way[2].matchAll(/Self::(\w+) =>\s*\{?\s*swatch\(([^)]*)\)/g)) {
      [...arm[2].matchAll(/0x([0-9A-Fa-f]{6})\b/g)].forEach((one, at) => put(`${way[1]}.${arm[1]}.${order[at]}`, one[1], from + arm.index));
    }
  }
  return { file, text, said };
}
