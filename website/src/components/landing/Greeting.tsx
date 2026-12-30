"use client";
import { useSyncExternalStore } from "react";

/** The part of the day, as the app's Welcome page has them. */
const part = () => {
  const hour = new Date().getHours();
  return hour >= 5 && hour < 12 ? 0 : hour >= 12 && hour < 18 ? 1 : hour >= 18 && hour < 23 ? 2 : 3;
};
const everyMinute = (changed: () => void) => {
  const timer = setInterval(changed, 60_000);
  return () => clearInterval(timer);
};

/**
 * Hello by the visitor's own clock. `words`: morning, afternoon, evening,
 * night, and the plain one in the page as built, which has no visitor yet.
 */
export function Greeting({ words }: { words: readonly string[] }) {
  return <p className="ld-greet">{words[useSyncExternalStore(everyMinute, part, () => 4)]}</p>;
}
