import { dateLocale } from "./languages";
import { changelogLanguage, type Language, type ReleaseNote } from "./site";

export const longDate = (date: string, lang: Language) => {
  const [y, m, d] = date.split("-").map(Number);
  return new Date(Date.UTC(y, m - 1, d)).toLocaleDateString(dateLocale(lang), { year: "numeric", month: "short", day: "numeric", timeZone: "UTC" });
};
// The intro, or else the first entry up to the end of its first sentence.
export function releaseSummary(note: ReleaseNote, lang: Language) {
  if (note.intro) return note.intro;
  const first = note.groups.find((g) => g.items.length)?.items[0];
  if (!first) return "";
  // Chinese and Japanese end sentences with "。" and take a full-width colon.
  const han = ["zh", "zh-TW", "ja"].includes(changelogLanguage(lang));
  const sentence = han ? first.text.split(/(?<=。)/)[0] : first.text.split(/(?<=\.)\s/)[0];
  return first.label ? first.label + (han ? "：" : ": ") + sentence : sentence;
}
