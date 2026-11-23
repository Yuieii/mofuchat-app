<script setup lang="ts">
import { Menu } from '@vuetify/v0';
import { FontAwesome } from '../icons';
import { menuItemCommonStyles } from './styles';
import { useTheme } from '../../../composables';

const { isLight } = useTheme();

const textLightness = isLight.value ? 500 : 300;

const classes = [
    ...menuItemCommonStyles,
    "flex", "flex-row", "justify-between", "items-center",
    `text-accent-${textLightness}`, `fill-accent-${textLightness}`
].join(" ");
</script>

<template>
    <Menu.SubActivator :class="classes">
        <slot />
        <FontAwesome.ChevronRight class="h-4 " />
    </Menu.SubActivator>
</template>