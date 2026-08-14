import type { ReactNode } from "react";
import type {
  DialogController,
  DialogManager,
  DialogCloseReason,
} from "@lucid-softworks/dialog-manager";

const dialogWidths = {
  sm: "max-w-lg",
  md: "max-w-xl",
  lg: "max-w-2xl",
  xl: "max-w-3xl",
} as const;

type HavenDialogOptions<TResult> = {
  id: string;
  ariaLabel: string;
  size?: keyof typeof dialogWidths;
  render: (close: () => void, success: (result: TResult) => void) => ReactNode;
  onClose?: (reason: DialogCloseReason) => void;
  onSuccess?: (result: TResult) => void;
};

export function openHavenDialog<TResult = void>(
  manager: DialogManager,
  options: HavenDialogOptions<TResult>,
) {
  let controller: DialogController<TResult>;
  controller = manager.open<TResult>({
    id: options.id,
    ariaLabel: options.ariaLabel,
    className: `m-auto max-h-[92vh] w-[calc(100%-2rem)] ${dialogWidths[options.size ?? "md"]} overflow-x-hidden overflow-y-auto rounded-2xl border border-[var(--separator)] bg-[var(--surface)] p-0 text-[var(--text)] shadow-2xl backdrop:bg-black/55 backdrop:backdrop-blur-[3px] max-sm:mb-0 max-sm:max-h-[94vh] max-sm:w-full max-sm:rounded-b-none`,
    content: options.render(
      () => controller.close(),
      (result) => controller.success(result),
    ),
    onClose: options.onClose,
    onSuccess: options.onSuccess,
  });
  return controller;
}
