<script setup lang="ts">
import { Backend } from '@/backend';
import { AppTooltip } from '../tooltip';

const { href } = defineProps<{
    href: string;
}>();
</script>

<template>
    <AppTooltip.Root>
        <AppTooltip.Activator>
            <span @click="Backend.openUrl(href)" class="underline cursor-pointer"><slot /></span>
        </AppTooltip.Activator>
        <AppTooltip.Content>
            <span>{{ href }}</span>
        </AppTooltip.Content>
    </AppTooltip.Root>
</template>