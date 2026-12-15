<script setup lang="ts">
import { AlertDialog } from "@vuetify/v0";
import { useTheme } from "@/composables";
import HStack from "../view/HStack.vue";
import MofuChatIcon from "../MofuChatIcon.vue";

const props = defineProps<{
    noLogo?: boolean
}>();

const { isLight } = useTheme();
</script>

<template>
    <AlertDialog.Title class="block text-base font-black" :class="isLight ? 'text-accent-700 fill-accent-700' : 'text-accent-100 fill-accent-100'" v-bind="$attrs">
        <HStack :spacing="2">
            <MofuChatIcon v-if="typeof noLogo === 'boolean' ? !noLogo : true" class="w-5 -my-0.5" />
            <div>
                <slot />
            </div>
        </HStack>
    </AlertDialog.Title>
</template>