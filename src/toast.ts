import { ref } from "vue";
import { Utils } from "./utils";

export type ToastPlacement = "top" | "corner";
export type ToastVariant = "info" | "success" | "warning" | "error";

export interface ToastItem {
    id: string;
    title: string;
    description?: string;
    variant: ToastVariant;
    placement: ToastPlacement;
    duration: number;
    timeout?: number;
}

export type AddToastOptions = Partial<Omit<ToastItem, "timeout">> & Required<Pick<ToastItem, Exclude<keyof ToastItem, "id" | "description" | "timeout" | "variant" | "placement" | "duration">>>;

const toasts = ref<ToastItem[]>([]);

function addToast(options: AddToastOptions) {
    const id = options.id ?? Utils.createUuid();
    const arr = toasts.value;

    const variant = options.variant ?? "info";
    const placement = options.placement ?? "top";
    const duration = placement === "top" ? 2500 : 5000;

    const prevToast = arr.find(t => t.id === id);
    if (prevToast) {
        clearTimeout(prevToast.timeout);
        prevToast.title = options.title;
        prevToast.description = options.description;
        prevToast.placement = placement;
        prevToast.duration = duration;
        prevToast.variant = variant;

        // @ts-ignore
        prevToast.timeout = setTimeout(() => { 
            removeToast(prevToast.id);
        }, duration);

        return;
    }

    let timeout: number | undefined = undefined;

    if (duration > 0) {
        // @ts-ignore
        timeout = setTimeout(() => { 
            removeToast(id);
        }, duration);
    }

    arr.push({
        ...options,
        id,
        timeout,
        duration,
        placement,
        variant,
    });
}

function removeToast(id: string) {
    const arr = toasts.value;
    const index = arr.findIndex(t => t.id === id);
    if (index < 0) return;

    arr.splice(index, 1);
}

function notifyPill(content: string, options: { variant?: ToastVariant, id?: string, duration?: number } = {}) {
    addToast({
        ...options,
        placement: "top",
        title: content,
    });
}

function notifyCard(title: string, description: string, options: { variant?: ToastVariant, id?: string, duration?: number } = {}) {
    addToast({
        ...options,
        placement: "corner",
        title,
        description
    });
}

export function useToasts() {
    return {
        toasts,
        addToast,
        removeToast,
        notifyPill,
        notifyCard,
    };
}