import MarkdownIt from "markdown-it";

const md = new MarkdownIt({ html: false, linkify: true });

const COMMENT = /<!--(?:[\s\S]*?-->\s*)?/g;

function uncommented(text: string): string {
  let left = text;
  let before: string;
  // taking one comment out can join the halves of another
  do {
    before = left;
    left = left.replace(COMMENT, "");
  } while (left !== before);
  return left;
}

export const composed = (text: string): string => md.render(uncommented(text));
