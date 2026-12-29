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
      en: "A fast local server, with a task manager and AI built in.",
      zh: "快速的本地服务器，内置任务管理器与 AI。",
    },
    summary: {
      en: "A free Windows app that runs Apache or Nginx, PHP and MariaDB or MySQL for your projects, with a fast task manager and its performance history built in.",
      zh: "免费的 Windows 应用，为你的项目运行 Apache 或 Nginx、PHP 与 MariaDB 或 MySQL，并内置带性能历史的快速任务管理器。",
    },
    points: [
      {
        en: "A local web server: Apache or Nginx, PHP and MariaDB or MySQL, with local domains and HTTPS.",
        zh: "本地网站服务器：Apache 或 Nginx、PHP 与 MariaDB 或 MySQL，带本地域名与 HTTPS。",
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
    name: `${brand.productName} Studio`,
    icon: "edit",
    tagline: {
      en: "A visual editor that shows your running app next to a chat with your own coding agent.",
      zh: "可视化编辑器：正在运行的应用与你自己的编程智能体对话并排显示。",
    },
    summary: {
      en: "Open a site from the Localhost page and change it by talking to the coding agent you already use, while the site updates beside the chat.",
      zh: "从 Localhost 页打开网站，与你已在使用的编程智能体对话来修改它，网站在对话旁随时更新。",
    },
    points: [
      {
        en: "Opens a site from the Localhost page and shows it at once.",
        zh: "从 Localhost 页打开网站并立即显示。",
      },
      {
        en: "Works with the coding agent you already use, and finds the ones installed on your PC.",
        zh: "使用你已在使用的编程智能体，并找到电脑上已安装的智能体。",
      },
      {
        en: "Can use {product} AI as its agent, with any model it routes.",
        zh: "可以把 {product} AI 用作智能体，使用它路由的任何模型。",
      },
    ],
    license: apache,
    source: "unpublished",
    availability: "soon",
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
      en: "Today {aiName} lives on the Intelligence page in {product}; an app of its own is coming later. It talks to the model you choose through {product} AI, and keeps the conversation in memory only.",
      zh: "目前 {aiName} 位于 {product} 的“智能”页，独立应用稍后推出。它通过 {product} AI 与你选择的模型对话，对话只保存在内存中。",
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

export const productIds = data.map((product) => product.id);

/** The products in one language. */
export const products = (lang: Language): Product[] =>
  data.map((product) => ({
    ...product,
    tagline: say(lang, product.tagline),
    summary: say(lang, product.summary),
    points: product.points.map((point) => say(lang, point)),
  }));

export const productOf = (lang: Language, id: ProductId) => products(lang).find((product) => product.id === id)!;

export const productPath = (id: ProductId) => `/products/${id}/`;

/** Where a product's changelog is: the app's own at /changelog/, the others beside it. */
export const changelogPath = (id: ProductId) => (id === "haskone" ? "/changelog/" : `/changelog/${id}/`);
