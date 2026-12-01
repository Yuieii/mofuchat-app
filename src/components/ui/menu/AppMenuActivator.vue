<script setup lang="ts">
import { Menu } from '@vuetify/v0';

</script>

<template>
    <Menu.Activator v-bind="$attrs" class="focus:outline-2 outline-offset-2 rounded-full outline-accent-300 outline-accent-alpha-50">
        <slot />
    </Menu.Activator>
</template>