import * as RadixSwitch from "@radix-ui/react-switch";

import { cn } from "@/lib/utils";

interface Props {
  checked: boolean;
  onCheckedChange: (checked: boolean) => void;
  disabled?: boolean;
  id?: string;
  className?: string;
  /**
   * "sm" is for dense toolbar chips; the default is the settings-row size.
   * Both share the same behavior, only the track/thumb metrics differ.
   */
  size?: "default" | "sm";
}

export function Switch({
  checked,
  onCheckedChange,
  disabled,
  id,
  className,
  size = "default",
}: Props) {
  const small = size === "sm";
  return (
    <RadixSwitch.Root
      id={id}
      checked={checked}
      disabled={disabled}
      onCheckedChange={onCheckedChange}
      className={cn(
        "relative flex shrink-0 items-center rounded-full border transition-colors",
        small
          ? "h-4 w-7 border-border-strong bg-surface-raised data-[state=checked]:border-primary data-[state=checked]:bg-primary"
          : "h-5 w-9 border-border bg-surface-sunken data-[state=checked]:bg-primary/60",
        className,
      )}
    >
      <RadixSwitch.Thumb
        className={cn(
          "block rounded-full shadow-sm transition-transform",
          small
            ? "size-3 translate-x-0.5 bg-muted data-[state=checked]:translate-x-3 data-[state=checked]:bg-primary-foreground"
            : "size-4 translate-x-0.5 bg-surface data-[state=checked]:translate-x-4.5 data-[state=checked]:bg-primary-foreground",
        )}
      />
    </RadixSwitch.Root>
  );
}
