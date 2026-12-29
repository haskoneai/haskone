"use client";
import "@/styles/replica-route.css";
import Replica from "@/components/replica/Replica";
import type { Dictionary } from "@/components/replica/i18n";
import { exact, patterns } from "@/components/replica/i18n/en";

// The demo's source text is Chinese; every other language shows the English
// app, as the pictures do (locales/en-US/format.json gives the joins and months).
const english: Dictionary = {
  exact,
  patterns,
  joins: { dateTime: "{date}, {time}", "range.times": "{from} – {to}", "range.dates": "{from} – {to}" },
  months: "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split(" "),
};

/**
 * The restored app replica in the home page's first tab: the whole window,
 * drawn at desktop pixels and scaled to the tab, with made-up readings that
 * move only while the tab can be seen (replica/sight.ts).
 */
export default function LiveApp() {
  return (
    <div className="ld-live-scroll" data-markdown="skip">
      <div className="ld-live">
        <div className="ld-live-desk">
          <Replica initialPage="processes" lang="en" dictionary={english} />
        </div>
      </div>
    </div>
  );
}
