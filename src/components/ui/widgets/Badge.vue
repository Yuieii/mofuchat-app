<template>
    <span :class="[
        'text-xs',
        'bg-app-subtext', 'text-app-text-inv', 'fill-app-text-inv',
        'px-2', 'py-1', 'leading-[1]', 'rounded-full', 'font-normal'
    ]">
        <slot />
    </span>
</template>