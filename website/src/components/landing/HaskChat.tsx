"use client";
import { useEffect, useRef, useState } from "react";
import { Icon as UiIcon, type UiIcon as UiName } from "@/components/replica/icons";
import { Icon } from "@/components/site/Icon";
import { brand, brandLogo } from "@/lib/brand";
import { Avatar } from "./Avatar";

/*
 * hask's page in the working demo (src-gpui/src/pages/ai_chat.rs). Nothing
 * is sent anywhere: the four starters have answers written here, and any
 * other question gets a note that says so.
 */
const router = `${brand.productName} AI`;

interface Starter {
  icon: UiName;
  name: string;
  ask: string;
  answer: string;
}
// A part between ``` lines is shown as code.
const starters: Starter[] = [
  {
    icon: "bug",
    name: "Explain an error",
    ask: "Explain this error and how to fix it: SQLSTATE[HY000] [2002] Connection refused",
    answer:
      "Your site reached the computer, but no database answered on that port. Usually the database is not running, or the site asks for the wrong port.\n\nStart Localhost, then check these lines in the site's .env file:\n```\nDB_HOST=127.0.0.1\nDB_PORT=3306\n```",
  },
  {
    icon: "code",
    name: "Write some code",
    ask: "Write a PHP function that turns a title into a web address",
    answer:
      "This keeps letters and numbers and joins them with dashes:\n```\nfunction slug(string $title): string\n{\n    $text = strtolower(trim($title));\n    return trim(preg_replace('/[^a-z0-9]+/', '-', $text), '-');\n}\n```\nslug('Hello, World!') returns hello-world.",
  },
  {
    icon: "storage",
    name: "Speed up a query",
    ask: "Make this SQL query faster and explain why: SELECT * FROM orders WHERE YEAR(created_at) = 2026",
    answer:
      "YEAR() runs on every row, so the database cannot use an index. Ask for a range of dates instead:\n```\nSELECT id, total, created_at\nFROM orders\nWHERE created_at >= '2026-01-01'\n  AND created_at <  '2027-01-01';\n```\nWith an index on created_at, it reads only the rows of that year.",
  },
  {
    icon: "document",
    name: "Improve some text",
    ask: "Improve this text and keep its meaning: We are sorry for the delay that was caused by us",
    answer: "“We're sorry for the delay.”\n\nIt says the same in fewer words, and an apology already means the delay was yours.",
  },
];
const elsewhere = `This is a demo, so only the four starters have answers here. In the app, ${router} sends your question to the model you choose, or picks one for you.`;

const models: [name: string, provider: string][] = [
  ["Automatic", `${router} picks for each question`],
  ["Gemini 2.5 Flash", "Google AI Studio"],
  ["Llama 3.3 70B", "Groq"],
  ["Qwen3 Coder", "OpenRouter"],
];

interface Turn {
  ask: string;
  answer: string;
  model: string;
}

function Answer({ text }: { text: string }) {
  return text.split("```").map((part, i) => {
    const body = part.replace(/^\n+|\n+$/g, "");
    if (!body) return null;
    return i % 2 ? <pre key={i}>{body}</pre> : <p key={i}>{body}</p>;
  });
}

export function HaskChat() {
  const [turns, setTurns] = useState<Turn[]>([]);
  const [shown, setShown] = useState(0);
  const [draft, setDraft] = useState("");
  const [model, setModel] = useState(0);
  const [picking, setPicking] = useState(false);
  const field = useRef<HTMLTextAreaElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const last = turns.at(-1);
  const writing = !!last && shown < last.answer.length;

  // The answer arrives a few letters at a time, as a model writes it.
  useEffect(() => {
    if (!last || shown >= last.answer.length) return;
    const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const timer = setTimeout(() => setShown(still ? last.answer.length : shown + 4), shown ? 24 : 600);
    return () => clearTimeout(timer);
  }, [last, shown]);
  useEffect(() => {
    if (list.current) list.current.scrollTop = list.current.scrollHeight;
  }, [turns, shown]);

  const send = () => {
    const ask = draft.trim();
    if (!ask || writing) return;
    const known = starters.find((starter) => starter.ask === ask);
    const answeredBy = known ? models[model || 1][0] : "Demo";
    setTurns([...turns, { ask, answer: known?.answer ?? elsewhere, model: answeredBy }]);
    setShown(0);
    setDraft("");
  };
  const begin = (ask: string) => {
    setDraft(ask);
    field.current?.focus();
  };

  return (
    <div className="lv-chat">
      {last ? (
        <>
          <button
            type="button"
            className="lv-btn lv-chat-new"
            onClick={() => {
              setTurns([]);
              setShown(0);
            }}
          >
            <Icon name="plus" size={15} /> New chat
          </button>
          <div className="lv-chat-list" ref={list} aria-live="polite" aria-busy={writing} tabIndex={0} role="log" aria-label={`Chat with ${brand.aiName}`}>
            {turns.map((turn, i) => (
              <div className="lv-turn" key={i}>
                <p className="lv-ask">{turn.ask}</p>
                <em>{turn.model}</em>
                {turn === last && !shown ? <p>…</p> : <Answer text={turn === last ? turn.answer.slice(0, shown) : turn.answer} />}
              </div>
            ))}
          </div>
        </>
      ) : (
        <div className="lv-chat-start">
          <span className="lv-face">
            <Avatar schedule="headline" />
          </span>
          <h3>What can I help with?</h3>
          <div className="lv-starters">
            {starters.map((starter) => (
              <button key={starter.name} type="button" onClick={() => begin(starter.ask)}>
                <UiIcon name={starter.icon} />
                {starter.name}
              </button>
            ))}
          </div>
        </div>
      )}
      <form
        className="lv-write"
        onSubmit={(event) => {
          event.preventDefault();
          send();
        }}
        onKeyDown={(event) => {
          // The demo window has shortcuts of its own.
          if (event.key === "Escape" && picking) {
            event.stopPropagation();
            setPicking(false);
          }
        }}
      >
        <textarea
          ref={field}
          rows={2}
          value={draft}
          placeholder="Write a message"
          aria-label="Write a message"
          onChange={(event) => setDraft(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
              event.preventDefault();
              send();
            }
          }}
        />
        <div className="lv-write-foot">
          <button type="button" className="lv-model" aria-expanded={picking} onClick={() => setPicking(!picking)}>
            <img className="lv-logo" src={brandLogo} alt="" />
            {models[model][0]}
            <Icon name="chevron" size={14} />
          </button>
          <button type="submit" className="lv-btn is-main" aria-disabled={!draft.trim() || writing}>
            Send
          </button>
        </div>
        {picking && (
          <div className="lv-offers">
            {models.map(([name, provider], i) => (
              <button
                key={name}
                type="button"
                aria-pressed={i === model}
                onClick={() => {
                  setModel(i);
                  setPicking(false);
                }}
              >
                {name}
                <em>{provider}</em>
              </button>
            ))}
          </div>
        )}
      </form>
      <p className="lv-chat-note">A demo with answers written in advance. Nothing you type is sent.</p>
    </div>
  );
}
