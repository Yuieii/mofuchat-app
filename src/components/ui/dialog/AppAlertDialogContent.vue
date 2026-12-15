<script setup lang="ts">
import { AlertDialog } from "@vuetify/v0";
import { useTheme } from "@/composables";

const { isLight } = useTheme();
</script>

<style lang="scss" scoped>
    .mf-dialog {
        --ue-transition-time: 0.2s;
        transform: scale(0.95) translate(0, 0);

        &::backdrop {
            background: hsla(var(--mofu-accent-color-h) var(--mofu-accent-color-s) 10% / 1);
        }

        &, &::backdrop {
            opacity: 0;

            transition:
                opacity var(--ue-transition-time),
                transform var(--ue-transition-time),
                overlay var(--ue-transition-time) allow-discrete,
                display var(--ue-transition-time) allow-discrete;
        }
    }

    .mf-dialog:open {
        opacity: 1;
        transform: scale(1) translate(0, 0);

        &::backdrop {
            opacity: 0.6;
        }
    }

    @starting-style {
        .mf-dialog:open {
            opacity: 0;
            transform: scale(0.95) translate(0, 0);

            &::backdrop {
                opacity: 0;
            }
        }
    }
</style>

<template>
    <AlertDialog.Content 
        class="mf-dialog m-auto backdrop-blur-xl rounded-2xl drop-shadow-[0_0_1em] select-none outline-none overflow-clip max-w-[55vw] min-w-80"
        :class="isLight ? 'drop-shadow-accent-200 drop-shadow-accent-alpha-50 bg-[#fffc]' : 'drop-shadow-accent-1000 drop-shadow-accent-alpha-50 bg-accent-800'"
        v-bind="$attrs">
        <slot />
    </AlertDialog.Content>
</template>