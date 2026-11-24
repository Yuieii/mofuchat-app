<script setup lang="ts">
import { AlertDialog } from '@vuetify/v0';
import { useTheme } from '../../../composables';

const { isLight } = useTheme();
</script>

<style lang="scss" scoped>
.mf-dialog-actionbar {
    & > * {
        border-color: hsla(var(--mofu-accent-color-h), var(--mofu-accent-color-s), 90%);
        
        &:where(.scheme-only-dark *) {
            border-color: hsla(var(--mofu-accent-color-h), var(--mofu-accent-color-s), 40%, 20%);
        }
    }
}
</style>

<template>
    <div class="mf-dialog-actionbar flex flex-row justify-stretch border-t-1 divide-x-1" :class="isLight ? 'border-accent-100' : 'border-accent-400 border-accent-alpha-20'">
        <slot />
    </div>
</template>