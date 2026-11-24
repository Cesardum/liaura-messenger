export interface EmoticonDef {
  code: string;
  label: string;
  symbol: string;
}

export const LIAURA_EMOTICONS: EmoticonDef[] = [
  { code: ":)", label: "Sorriso", symbol: "😊" },
  { code: ":D", label: "Alegre", symbol: "😄" },
  { code: ";)", label: "Piscada", symbol: "😉" },
  { code: ":P", label: "Brincalhão", symbol: "😛" },
  { code: ":O", label: "Surpreso", symbol: "😮" },
  { code: ":(", label: "Triste", symbol: "😔" },
  { code: "<3", label: "Coração", symbol: "💜" },
  { code: "(y)", label: "Joinha", symbol: "👍" },
  { code: "(star)", label: "Estrela", symbol: "⭐" },
  { code: "(crown)", label: "Coroa LiAura", symbol: "👑" },
  { code: "(fire)", label: "Fogo", symbol: "🔥" },
  { code: "(spark)", label: "Brilho", symbol: "✨" },
  { code: "(ok)", label: "Confirmado", symbol: "👌" },
  { code: "(wave)", label: "Aceno", symbol: "👋" },
  { code: "(music)", label: "Música", symbol: "🎵" },
  { code: "(coffee)", label: "Café", symbol: "☕" },
];

export type MessageSegment =
  | { type: "text"; value: string }
  | { type: "emoticon"; value: EmoticonDef };

export function parseEmoticonSegments(text: string): MessageSegment[] {
  const byCode = new Map(LIAURA_EMOTICONS.map((e) => [e.code, e]));
  const tokens = text.split(/(\s+)/);
  return tokens.map((tok) => {
    const found = byCode.get(tok);
    return found ? { type: "emoticon", value: found } : { type: "text", value: tok };
  });
}
