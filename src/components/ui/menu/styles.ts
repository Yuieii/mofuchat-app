export const menuItemCommonStyles = [
    "px-3",
    "py-1.5",
    "text-sm",
    "hover:bg-app-subtext",
    "hover:text-app-text-inv", "hover:fill-app-text-inv",
    "rounded-lg",
    "min-w-35",
    "not-hover:focus:bg-subtle-bg-3",
    "focus:outline-none",
];

export const popoverCommonStyles = [
    "mf-menu-surface",
    "open:flex", "rounded-xl", 
    "border-1", "border-subtle-border-2", "bg-overlay-bg-1",
    "shadow-[0_0_0.5em]", "shadow-subtle-border-1",
    "overflow-y-auto", "max-h-[85vh]"
];

export const menuContentCommonStyles = [
    ...popoverCommonStyles,
    "flex-col", "gap-1", "p-1",
    "focus:outline-accent-300",
    "outline-accent-alpha-50",
];