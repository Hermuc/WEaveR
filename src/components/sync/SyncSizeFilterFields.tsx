import { useState } from "react";

import { useTranslation } from "@/i18n/hooks";
import type { TranslationKey } from "@/i18n/types";
import { Row } from "@/components/settings/SettingsDialogShared";
import {
  parseMbInput,
  validateSyncFilter,
  type SyncFilterError,
  type SyncSizeFilter,
} from "@/lib/syncConfig";

interface Props {
  value: SyncSizeFilter;
  onChange: (value: SyncSizeFilter) => void;
  disabled?: boolean;
  /** "rows" renders full-width settings rows; "inline" is the compact card form. */
  variant?: "inline" | "rows";
}

const ERROR_KEYS: Record<SyncFilterError, TranslationKey> = {
  invalid_number: "settings.sync_size_filter_invalid_number",
  negative: "settings.sync_size_filter_negative",
  min_greater_than_max: "settings.sync_size_filter_min_max",
};

function display(value: number): string {
  return String(value);
}

/**
 * Shared min/max size filter editor for the sync page and the settings tab.
 *
 * The text is kept locally while typing so values like "2." or "0.5" do not
 * collapse to 0 mid-keystroke; the parsed value is committed on blur/Enter and
 * rejected with a visible message when invalid.
 */
export default function SyncSizeFilterFields({
  value,
  onChange,
  disabled,
  variant = "inline",
}: Props) {
  const { t } = useTranslation();
  const [minText, setMinText] = useState(display(value.min_mb));
  const [maxText, setMaxText] = useState(display(value.max_mb));
  const [prevValue, setPrevValue] = useState(value);
  const [error, setError] = useState<SyncFilterError | null>(null);

  // React's sanctioned "adjust state during render" pattern: if the parent
  // replaces the filter (e.g. a fresh sync_config_get result), reset the two
  // drafts without an effect and without an extra paint.
  if (value.min_mb !== prevValue.min_mb || value.max_mb !== prevValue.max_mb) {
    setPrevValue(value);
    setMinText(display(value.min_mb));
    setMaxText(display(value.max_mb));
  }

  const commit = (field: "min_mb" | "max_mb", text: string) => {
    const parsed = parseMbInput(text);
    if (parsed === null) {
      setError("invalid_number");
      return;
    }
    const next: SyncSizeFilter = { ...value, [field]: parsed };
    const validation = validateSyncFilter(next);
    if (validation) {
      setError(validation);
      return;
    }
    setError(null);
    if (next[field] !== value[field]) onChange(next);
  };

  const handleKeyDown = (
    event: React.KeyboardEvent<HTMLInputElement>,
    field: "min_mb" | "max_mb",
    text: string,
  ) => {
    if (event.key === "Enter") {
      event.preventDefault();
      commit(field, text);
    }
  };

  const inputClass =
    "w-24 rounded-md border border-white/10 bg-surface-sunken/40 px-2.5 py-1.5 text-xs text-foreground focus:ring-1 focus:ring-primary/50 focus:outline-none disabled:opacity-40";

  if (variant === "rows") {
    return (
      <>
        <Row label={t("settings.sync_min_mb")} id="sync-filter-min">
          <input
            id="sync-filter-min"
            type="number"
            min={0}
            step="0.1"
            inputMode="decimal"
            value={minText}
            disabled={disabled}
            onChange={(event) => setMinText(event.target.value)}
            onBlur={() => commit("min_mb", minText)}
            onKeyDown={(event) => handleKeyDown(event, "min_mb", minText)}
            className={inputClass}
          />
        </Row>
        <Row label={t("settings.sync_max_mb")} id="sync-filter-max">
          <input
            id="sync-filter-max"
            type="number"
            min={0}
            step="0.1"
            inputMode="decimal"
            value={maxText}
            disabled={disabled}
            onChange={(event) => setMaxText(event.target.value)}
            onBlur={() => commit("max_mb", maxText)}
            onKeyDown={(event) => handleKeyDown(event, "max_mb", maxText)}
            className={inputClass}
          />
        </Row>
        {error && (
          <p className="pb-2 text-[11px] text-danger" role="alert">
            {t(ERROR_KEYS[error])}
          </p>
        )}
      </>
    );
  }

  return (
    <div className="flex flex-col gap-1.5">
      <div className="flex flex-wrap items-end gap-3">
        <label className="flex flex-col gap-1 text-[11px] text-muted">
          {t("settings.sync_min_mb")}
          <input
            type="number"
            min={0}
            step="0.1"
            inputMode="decimal"
            value={minText}
            disabled={disabled}
            onChange={(event) => setMinText(event.target.value)}
            onBlur={() => commit("min_mb", minText)}
            onKeyDown={(event) => handleKeyDown(event, "min_mb", minText)}
            className={inputClass}
          />
        </label>
        <label className="flex flex-col gap-1 text-[11px] text-muted">
          {t("settings.sync_max_mb")}
          <input
            type="number"
            min={0}
            step="0.1"
            inputMode="decimal"
            value={maxText}
            disabled={disabled}
            onChange={(event) => setMaxText(event.target.value)}
            onBlur={() => commit("max_mb", maxText)}
            onKeyDown={(event) => handleKeyDown(event, "max_mb", maxText)}
            className={inputClass}
          />
        </label>
      </div>
      {error && (
        <p className="text-[11px] text-danger" role="alert">
          {t(ERROR_KEYS[error])}
        </p>
      )}
    </div>
  );
}
