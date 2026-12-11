import { useTranslation } from "@/i18n/hooks";
import type { TranslationKey } from "@/i18n/types";

const FAQ_ITEMS: { question: TranslationKey; answer: TranslationKey }[] = [
  { question: "sync.faq_adb_q", answer: "sync.faq_adb_a" },
  { question: "sync.faq_hidden_q", answer: "sync.faq_hidden_a" },
  { question: "sync.faq_slow_q", answer: "sync.faq_slow_a" },
  { question: "sync.faq_new_q", answer: "sync.faq_new_a" },
  { question: "sync.faq_switch_q", answer: "sync.faq_switch_a" },
];

/** Collapsible FAQ distilled from we-sync's user guide. */
export default function SyncFaq() {
  const { t } = useTranslation();

  return (
    <section className="rounded-xl border border-white/5 bg-surface-raised/40 p-4">
      <h2 className="text-xs font-semibold text-foreground">
        {t("sync.faq_title")}
      </h2>
      <div className="mt-2 space-y-1.5">
        {FAQ_ITEMS.map((item) => (
          <details key={item.question} className="group rounded-md bg-white/5 px-3 py-2">
            <summary className="cursor-pointer list-none text-[11px] font-medium text-foreground">
              {t(item.question)}
            </summary>
            <p className="mt-1.5 text-[11px] leading-relaxed text-muted">
              {t(item.answer)}
            </p>
          </details>
        ))}
      </div>
    </section>
  );
}
