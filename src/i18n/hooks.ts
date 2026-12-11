import { useCallback } from "react";
import { useTranslation as useI18nextTranslation } from "react-i18next";
import type { i18n as I18n } from "i18next";
import type { TranslationKey, InterpolationParams } from "./types";

/**
 * Type-safe wrapper around useTranslation hook.
 * Provides autocomplete for translation keys and enforces interpolation params.
 */
export function useTranslation(): {
  t: <K extends TranslationKey>(
    key: K,
    ...args: InterpolationParams<K> extends void ? [] : [InterpolationParams<K>]
  ) => string;
  i18n: I18n;
} {
  const { t: originalT, i18n } = useI18nextTranslation();

  // Type-safe translation function.
  //
  // useCallback is essential, not cosmetic: without it every render creates a
  // new `t` identity. Any effect that lists `t` in its dependencies then runs
  // on every render, and an effect that also updates shared state re-renders
  // the component forever. That exact loop froze the Collections view.
  const t = useCallback(
    <K extends TranslationKey>(
      key: K,
      ...args: InterpolationParams<K> extends void
        ? []
        : [InterpolationParams<K>]
    ): string => {
      const params = args[0];
      return String(originalT(key, params as never));
    },
    [originalT],
  );

  return { t, i18n };
}


