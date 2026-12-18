<script setup lang="ts">
import { AlertDialog } from "@vuetify/v0";
import { useTheme } from "@/composables";
import HStack from "../view/HStack.vue";
import MofuChatIcon from "../MofuChatIcon.vue";

const props = defineProps<{
    noLogo?: boolean
}>();
</script>

<template>
    <AlertDialog.Title class="block text-base text-app-text font-black" v-bind="$attrs">
        <HStack :spacing="2">
            <MofuChatIcon v-if="typeof noLogo === 'boolean' ? !noLogo : true" class="w-5 -my-0.5" />
            <div>
                <slot />
            </div>
        </HStack>
    </AlertDialog.Title>
</template>