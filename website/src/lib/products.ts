// The products the site presents. Each has its own license and, where it has one,
// its own repository: later products need not be open source, so `source` may say
// that the code is closed instead of linking it. Words are written in English and
// Simplified Chinese here; the other languages come from src/locales/<language>.json.
import { brand } from "./brand";
import { localize } from "./site-i18n";
import { released, type Language } from "./site";

export type ProductId = "haskone" | "studio" | "hask";

/** Where a product's code is: a repository, not published yet, or closed. */
export type Source = { repository: string } | "unpublished" | "closed";

/** Whether it can be had: on its own, inside another product for now, or not yet. */
export type Availability = "available" | "included" | "soon";

export interface License {
  name: string;
  url: string;
}

interface Words {
  en: string;
  zh: string;
}

interface ProductData {
  id: ProductId;
  name: string;
  icon: "monitor" | "edit" | "spark";
  /** Shown as the animated assistant face instead of the icon. */
  face?: boolean;
  tagline: Words;
  summary: Words;
  points: Words[];
  license: License;
  source: Source;
  availability: Availability;
  /** The product it comes with for now, for `included`. */
  partOf?: ProductId;
  /** A part of another product with a license of its own: only the legal page lists it, linking this page. */
  page?: string;
  /** What it is based on, for the legal page. */
  basedOn?: { name: string; url: string; author?: string; license: License };
}

const agpl: License = { name: "AGPL-3.0", url: "https://www.gnu.org/licenses/agpl-3.0.html" };
const apache: License = { name: "Apache-2.0", url: "https://www.apache.org/licenses/LICENSE-2.0" };
const appSource: Source = brand.repository ? { repository: brand.repository } : "unpublished";

const data: ProductData[] = [
  {
    id: "haskone",
    name: brand.productName,
    icon: "monitor",
    tagline: {
      en: "A fast local server, with a system monitor and local AI built in.",
      zh: "快速的本地服务器，内置系统监控与本地 AI。",
    },
    summary: {
      en: "A free app that runs Apache or Nginx, PHP and MariaDB or MySQL for your projects, with a fast system monitor and local AI built in.",
      zh: "免费应用，为你的项目运行 Apache 或 Nginx、PHP 与 MariaDB 或 MySQL，并内置快速的系统监控与本地 AI。",
    },
    points: [
      {
        en: "A local web server: Apache or Nginx, PHP and MariaDB or MySQL, with local domains and HTTPS.",
        zh: "本地网站服务器：Apache 或 Nginx、PHP 与 MariaDB 或 MySQL，带本地域名与 HTTPS。",
      },
      {
        en: "Studio, a visual editor: your running site next to a chat with your own coding agent.",
        zh: "可视化编辑器 Studio：运行中的网站与你自己的编程智能体对话并排显示。",
      },
      {
        en: "In Labs: one address for AI models, with free and paid models, your own keys and models that run on your PC.",
        zh: "实验功能：AI 模型的统一地址，包括免费与付费模型、自己的密钥，以及在电脑上运行的模型。",
      },
      {
        en: "Processes, performance and its history, services, startup apps and connections.",
        zh: "进程、性能及其历史、服务、启动项与网络连接。",
      },
      {
        en: "In Labs: the other devices on your local network.",
        zh: "实验功能：本地网络上的其他设备。",
      },
    ],
    license: agpl,
    source: appSource,
    availability: released ? "available" : "soon",
    basedOn: { name: brand.upstream.name, url: brand.upstream.repository, license: agpl },
  },
  {
    id: "studio",
    name: "Studio",
    icon: "edit",
    page: "/docs/studio/",
    tagline: { en: "Studio, a visual editor: your running site next to a chat with your own coding agent.", zh: "可视化编辑器 Studio：运行中的网站与你自己的编程智能体对话并排显示。" },
    summary: { en: "Studio, a visual editor: your running site next to a chat with your own coding agent.", zh: "可视化编辑器 Studio：运行中的网站与你自己的编程智能体对话并排显示。" },
    points: [],
    license: apache,
    source: "unpublished",
    availability: "included",
    partOf: "haskone",
    basedOn: { name: "Gui", url: "https://github.com/brijr/gui", author: "Bridger Tower", license: apache },
  },
  {
    id: "hask",
    name: brand.aiName,
    icon: "spark",
    face: true,
    tagline: {
      en: "An AI assistant that talks to any model: free ones, your own keys, or one that runs on your PC.",
      zh: "与任何模型对话的 AI 助手：免费模型、自己的密钥，或在电脑上运行的模型。",
    },
    summary: {
      en: "Today {aiName} lives on the Intelligence page in {product}; an app of its own is coming later. It talks to the model you choose through {product} AI, and saves your chats on your own computer.",
      zh: "目前 {aiName} 位于 {product} 的“智能”页，独立应用稍后推出。它通过 {product} AI 与你选择的模型对话，对话保存在你自己的电脑上。",
    },
    points: [
      {
        en: "Free and paid models through one address, with your own keys.",
        zh: "通过同一地址使用免费与付费模型，使用自己的密钥。",
      },
      {
        en: "Local models through llama.cpp, which work without the internet.",
        zh: "通过 llama.cpp 使用本地模型，无需联网。",
      },
      {
        en: "One switch pauses all AI on your PC.",
        zh: "一个开关即可暂停电脑上的所有 AI。",
      },
    ],
    license: agpl,
    source: appSource,
    availability: "included",
    partOf: "haskone",
  },
];

const say = (lang: Language, words: Words) => (lang === "zh" ? localize(lang, words.zh) : localize(lang, words.en));

export interface Product extends Omit<ProductData, "tagline" | "summary" | "points"> {
  tagline: string;
  summary: string;
  points: string[];
}

export const productIds = data.filter((product) => !product.page).map((product) => product.id);

/** The products in one language, and the parts of them that have a license of their own. */
export const licensed = (lang: Language): Product[] =>
  data.map((product) => ({
    ...product,
    tagline: say(lang, product.tagline),
    summary: say(lang, product.summary),
    points: product.points.map((point) => say(lang, point)),
  }));

/** The products in one language. */
export const products = (lang: Language) => licensed(lang).filter((product) => !product.page);

export const productOf = (lang: Language, id: ProductId) => products(lang).find((product) => product.id === id)!;

export const productPath = (id: ProductId) => `/products/${id}/`;

/** Where a product's changelog is: the app's own at /changelog/, the others beside it. */
export const changelogPath = (id: ProductId) => (id === "haskone" ? "/changelog/" : `/changelog/${id}/`);
