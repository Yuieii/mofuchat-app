import { h, type Component } from "vue";
import { FontAwesomeComponentDefinitions } from "../../../types/fontawesome-icons";

export type IconVariant = "solid" | "regular";

type Definition = {
    [P in IconVariant]: Component
};

function wrapComponent(definition: Partial<Definition>): Component<{
    variant?: IconVariant
}> {
    const variants = Object.keys(definition);
    const defaultVariant = variants.includes("solid") ? "solid" : Object.keys(definition)[0] as IconVariant;
    if (!defaultVariant) {
        throw new Error("No variant available?");
    }

    return {
        props: {
            variant: defaultVariant
        },
        setup(props) {
            const variant = props.variant ?? defaultVariant;
            return () => h(definition[variant]!);
        }
    }
}

const modules = import.meta.glob("/src/assets/fa/*.svg", {
    query: "?component",
    eager: true,
    import: "default"
});

type FontAwesome = {
    [P in keyof FontAwesomeComponentDefinitions]: Component<{
        variant?: FontAwesomeComponentDefinitions[P]
    }>
};

function makeExport(): FontAwesome {
    console.log(modules);
    
    const definitionsMap: Record<string, Partial<Definition>> = {};
    
    for (const key in modules) {
        const fileName = key.split("/").reverse()[0].split(".svg")[0];
        const splits = fileName.split("-");

        splits.pop();
        const variant = splits.pop()! as IconVariant;

        const componentName = splits.map(c => c[0].toUpperCase() + c.substring(1)).join("");
        const definition = definitionsMap[componentName] ??= {};
        definition[variant] = modules[key] as Component;
    }

    // @ts-ignore
    const result: FontAwesome = {};

    for (const key in definitionsMap) {
        // @ts-ignore
        result[key] = wrapComponent(definitionsMap[key]);
    }
    
    return result;
}

export const FontAwesome = makeExport();