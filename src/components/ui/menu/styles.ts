export const menuItemCommonStyles = [
    "px-3",
    "py-1.5",
    "text-sm",
    "hover:bg-accent-500",
    "hover:text-white", "hover:fill-white",
    "rounded-lg",
    "min-w-35",
    "not-hover:focus:bg-accent-300",
    "not-hover:focus:bg-accent-alpha-30",
    "focus:outline-none",
];

export const popoverCommonStyles = [
    "mf-menu-surface",
    "open:flex", "rounded-xl", 
    "border-1", "border-accent-300", "dark:border-accent-700", "bg-white", "dark:bg-accent-800",
    "shadow-[0_0_0.5em]", "shadow-accent-500", "dark:shadow-accent-700", "shadow-accent-alpha-50",
    "overflow-y-auto", "max-h-[85vh]"
];

export const menuContentCommonStyles = [
    ...popoverCommonStyles,
    "flex-col", "gap-1", "p-1",
    "focus:outline-accent-300",
    "outline-accent-alpha-50",
];