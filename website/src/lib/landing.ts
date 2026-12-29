/*
 * The home page's words, one file per language in locales/landing/. English is
 * the source; {product}, {aiName} and {upstream} are the active brand's names.
 * scripts/tests/website-locales.test.mjs compares every language with it.
 */
import de from "../locales/landing/de.json";
import en from "../locales/landing/en.json";
import es from "../locales/landing/es.json";
import fr from "../locales/landing/fr.json";
import ja from "../locales/landing/ja.json";
import ko from "../locales/landing/ko.json";
import ru from "../locales/landing/ru.json";
import tr from "../locales/landing/tr.json";
import uk from "../locales/landing/uk.json";
import zhTw from "../locales/landing/zh-TW.json";
import zh from "../locales/landing/zh.json";
import type { Language } from "./languages";

export type LandingWords = typeof en;
export const landing: Record<Language, LandingWords> = { zh, "zh-TW": zhTw, en, es, de, ja, ko, fr, ru, tr, uk };
