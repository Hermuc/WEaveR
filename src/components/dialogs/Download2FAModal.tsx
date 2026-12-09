import { useState, useEffect } from "react";
import * as Dialog from "@radix-ui/react-dialog";
import { KeyRound, Smartphone } from "lucide-react";
import { useTranslation } from "@/i18n/hooks";
import { tryInvoke } from "@/lib/tauri";
import { listen } from "@tauri-apps/api/event";
import { EVENTS } from "@/lib/events";
import { AnimatePresence, motion } from "framer-motion";

type TwoFactorMode = "code" | "appConfirm";

export default function Download2FAModal() {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const [pubfileid, setPubfileid] = useState("");
  const [code, setCode] = useState("");
  const [busy, setBusy] = useState(false);
  const [isAuth, setIsAuth] = useState(false);
  const [mode, setMode] = useState<TwoFactorMode>("code");

  useEffect(() => {
    const unlisteners: Array<() => void> = [];

    const register = (event: string, handler: (payload: unknown) => void) => {
      void listen(event, (e: { payload: unknown }) => handler(e.payload)).then(
        (u: () => void) => unlisteners.push(u),
      );
    };

    register(EVENTS.DOWNLOAD_REQUIRE_2FA, (payload) => {
      setPubfileid(payload as string);
      setIsAuth(false);
      setMode("code");
      setCode("");
      setOpen(true);
    });

    register(EVENTS.AUTH_REQUIRE_2FA, (payload) => {
      setPubfileid(payload as string); // It's actually username here
      setIsAuth(true);
      setMode("code");
      setCode("");
      setOpen(true);
    });

    // DepotDownloader prints "STEAM GUARD! Use the Steam Mobile App to
    // confirm your sign in..." when Steam wants a phone tap. There is no code
    // to type, so show the instruction instead of the code box. The download
    // backend treats this prompt as "started" and waits up to 5 minutes.
    register(EVENTS.DOWNLOAD_REQUIRE_APP_CONFIRM, () => {
      setMode("appConfirm");
      setCode("");
      setOpen(true);
    });

    register(EVENTS.AUTH_REQUIRE_APP_CONFIRM, () => {
      setIsAuth(true);
      setMode("appConfirm");
      setCode("");
      setOpen(true);
    });

    return () => {
      unlisteners.forEach((u) => u());
    };
  }, []);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (mode === "appConfirm") return;
    if (!code.trim()) return;
    setBusy(true);
    try {
      if (isAuth) {
        await tryInvoke("accounts_submit_2fa", { username: pubfileid, code: code.trim() });
      } else {
        await tryInvoke("download_submit_2fa", { pubfileid, code: code.trim() });
      }
      setOpen(false);
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog.Root open={open} onOpenChange={(val) => { if (!busy) setOpen(val); }}>
      <AnimatePresence>
        {open && (
          <Dialog.Portal forceMount>
            <Dialog.Overlay className="fixed inset-0 z-100 bg-background/80 backdrop-blur-sm transition-opacity" />
            <div className="pointer-events-none fixed inset-0 z-100 flex items-center justify-center p-4">
              <Dialog.Content
                asChild
                onInteractOutside={(e) => {
                  e.preventDefault();
                }}
              >
                <motion.div
                  initial={{ opacity: 0, scale: 0.95, y: 10 }}
                  animate={{ opacity: 1, scale: 1, y: 0 }}
                  exit={{ opacity: 0, scale: 0.95, y: 10 }}
                  className="pointer-events-auto w-full max-w-sm overflow-hidden rounded-xl border border-border/50 bg-background/95 shadow-2xl backdrop-blur-xl"
                >
                  <form onSubmit={handleSubmit} className="p-6">
                    {mode === "appConfirm" ? (
                      <>
                        <div className="mb-6 flex flex-col items-center text-center">
                          <div className="bg-accent/50 text-accent-foreground mb-4 flex size-12 items-center justify-center rounded-full ring-4 ring-background">
                            <Smartphone className="size-6" />
                          </div>
                          <Dialog.Title className="mb-1 text-lg font-semibold tracking-tight">
                            {t("settings.download_app_confirm_title")}
                          </Dialog.Title>
                          <Dialog.Description className="text-sm text-muted">
                            {t("settings.login_mobile_confirm")}
                          </Dialog.Description>
                        </div>
                        <Dialog.Close asChild>
                          <button type="button" className="btn-secondary w-full">
                            {t("settings.download_app_confirm_close")}
                          </button>
                        </Dialog.Close>
                      </>
                    ) : (
                      <>
                        <div className="mb-6 flex flex-col items-center text-center">
                          <div className="bg-accent/50 text-accent-foreground mb-4 flex size-12 items-center justify-center rounded-full ring-4 ring-background">
                            <KeyRound className="size-6" />
                          </div>
                          <Dialog.Title className="mb-1 text-lg font-semibold tracking-tight">
                            Steam Guard 2FA
                          </Dialog.Title>
                          <Dialog.Description className="text-sm text-muted">
                            Enter the code from your Steam Mobile Authenticator or email.
                          </Dialog.Description>
                        </div>

                        <div className="mb-6">
                          <input
                            type="text"
                            autoFocus
                            value={code}
                            onChange={(e) => setCode(e.target.value)}
                            placeholder="XXXXX"
                            className="border-input focus:border-accent focus:ring-accent w-full rounded-md border bg-background/50 px-3 py-2 text-center text-lg font-medium tracking-widest placeholder:tracking-normal focus:ring-1 focus:outline-none disabled:opacity-50"
                            disabled={busy}
                            maxLength={10}
                          />
                        </div>

                        <div className="flex gap-3">
                          <Dialog.Close asChild>
                            <button
                              type="button"
                              className="btn-secondary flex-1"
                              disabled={busy}
                            >
                              Cancel
                            </button>
                          </Dialog.Close>
                          <button
                            type="submit"
                            className="btn-primary flex-1"
                            disabled={busy || !code.trim()}
                          >
                            {busy && <span className="mr-2 inline-block size-3 animate-spin rounded-full border-2 border-current border-t-transparent" />}
                            Submit
                          </button>
                        </div>
                      </>
                    )}
                  </form>
                </motion.div>
              </Dialog.Content>
            </div>
          </Dialog.Portal>
        )}
      </AnimatePresence>
    </Dialog.Root>
  );
}
