// Server-side catalogs. Only the selected catalog is passed to client islands.
import tw from "../locales/zh-TW.json";
import es from "../locales/es.json";
import de from "../locales/de.json";
import ja from "../locales/ja.json";
import ko from "../locales/ko.json";
import fr from "../locales/fr.json";
import ru from "../locales/ru.json";
import tr from "../locales/tr.json";
import uk from "../locales/uk.json";
import { languages, type Language } from "./languages";
import { translateValue, type Messages } from "./translate";
import { branded } from "./brand";
import { chineseDocsLabels } from "./document-labels";

const catalogs: Partial<Record<Language, Messages>> = { "zh-TW": tw, es, de, ja, ko, fr, ru, tr, uk };
const empty: Messages = {};
export const messagesFor = (lang: Language): Messages => catalogs[lang] ?? empty;
// Marketing and policy text render on the server; client islands receive only
// the words the document search can display.
const clientKeys = new Set([
  ...Object.keys(chineseDocsLabels).map(key => key.split("(")[0]),
  "Search documentation in Simplified Chinese", "Stable", "Development", "Select", "Open",
]);
export const clientMessagesFor = (lang: Language): Messages => Object.fromEntries(Object.entries(messagesFor(lang)).filter(([key]) => clientKeys.has(key)));
export const localize = <T>(lang: Language, value: T): T => translateValue(messagesFor(lang), value, branded);
export const copyFor = <T extends { zh: unknown; en: unknown }>(lang: Language, base: T): T["en"] =>
  // Simplified Chinese is a source language: nothing to translate, but the placeholder still needs filling.
  (lang === "zh" ? translateValue(empty, base.zh, branded) : localize(lang, base.en)) as T["en"];
export const withLanguages = <T extends { zh: unknown; en: unknown }>(base: T): Record<Language, T["en"]> =>
  Object.fromEntries(languages.map(({ id }) => [id, copyFor(id, base)])) as Record<Language, T["en"]>;
