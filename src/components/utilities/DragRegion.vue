<script setup lang="ts">
import { cloneVNode, Fragment, isVNode, useSlots, VNode, VNodeArrayChildren, VNodeChild } from 'vue';

const slots = useSlots();

function renderChilds() {
    if (!slots.default) return null;

    const rawNodes = slots.default();

    const children = rawNodes.flatMap(node =>
        node.type === Fragment && Array.isArray(node.children) ?
            node.children :
            [node]
    );

    return children.map(node => { 
        if (!isVNode(node)) return node;
        return cloneVNode(node, { "data-tauri-drag-region": "" });
    });
}
</script>

<template>
    <component :is="renderChilds" />
</template>