import { createContext, use } from "react";
import type { LanguageCode } from "../ipc";
import { en } from "./en";
import { es } from "./es";

export type Messages = typeof es;

export const messages: Record<LanguageCode, Messages> = { es, en };

export const LanguageContext = createContext<LanguageCode>("es");

export function useText() {
  const language = use(LanguageContext);
  return { language, t: messages[language] };
}
