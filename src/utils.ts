import { Root } from "mdast";
import remarkCjkFriendly from "remark-cjk-friendly";
import remarkGfm from "remark-gfm";
import remarkParse from "remark-parse";
import { unified } from "unified";
import remarkDiscord from "./remark/remarkDiscord";
import { remarkCallout } from "./remark/remarkCallout";
import { MofuComment } from "./stores/events";
import { PRODUCT_NAME } from "./constants";

export const Utils = {
    /**
     * Converts an RGB color value to HSL. Conversion formula
     * adapted from http://en.wikipedia.org/wiki/HSL_color_space.
     * Assumes r, g, and b are contained in the set [0, 255] and
     * returns h, s, and l in the set [0, 1].
     *
     * @param   {number}   r       The red color value
     * @param   {number}   g       The green color value
     * @param   {number}   b       The blue color value
     * @return  {number[]}         The HSL representation
     */
    rgbToHsl(r: number, g: number, b: number): [h: number, s: number, l: number] {
        r /= 255, g /= 255, b /= 255;
        let max = Math.max(r, g, b), min = Math.min(r, g, b);
        let h = 0, s = 0, l = (max + min) / 2;

        if (max == min) {
            h = s = 0; // achromatic
        } else {
            let d = max - min;
            s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
            switch (max) {
                case r: h = (g - b) / d + (g < b ? 6 : 0); break;
                case g: h = (b - r) / d + 2; break;
                case b: h = (r - g) / d + 4; break;
            }
            h /= 6;
        }

        return [h, s, l];
    },

    /**
     * Converts an HSL color value to RGB. Conversion formula
     * adapted from https://en.wikipedia.org/wiki/HSL_color_space.
     * Assumes h, s, and l are contained in the set [0, 1] and
     * returns r, g, and b in the set [0, 255].
     *
     * @param   {number}  h       The hue
     * @param   {number}  s       The saturation
     * @param   {number}  l       The lightness
     * @return  {Array}           The RGB representation
     */
    hslToRgb(h: number, s: number, l: number): [r: number, g: number, b: number] {
        let r, g, b;

        if (s === 0) {
            r = g = b = l; // achromatic
        } else {
            const q = l < 0.5 ? l * (1 + s) : l + s - l * s;
            const p = 2 * l - q;

            function hueToRgb(p: number, q: number, t: number): number {
                if (t < 0) t += 1;
                if (t > 1) t -= 1;
                if (t < 1 / 6) return p + (q - p) * 6 * t;
                if (t < 1 / 2) return q;
                if (t < 2 / 3) return p + (q - p) * (2 / 3 - t) * 6;
                return p;
            };

            r = hueToRgb(p, q, h + 1 / 3);
            g = hueToRgb(p, q, h);
            b = hueToRgb(p, q, h - 1 / 3);
        }

        return [Math.round(r * 255), Math.round(g * 255), Math.round(b * 255)];
    },

    rgbToHsv(r: number, g: number, b: number): [h: number, s: number, v: number] { 
        r /= 255, g /= 255, b /= 255;
        let max = Math.max(r, g, b), min = Math.min(r, g, b);
        let h = 0, s = 0, v = max;

        let d = max - min;
        s = max == 0 ? 0 : d / max;

        if (max == min) {
            h = 0; // achromatic
        } else {
            switch (max) {
                case r: h = (g - b) / d + (g < b ? 6 : 0); break;
                case g: h = (b - r) / d + 2; break;
                case b: h = (r - g) / d + 4; break;
            }
            h /= 6;
        }

        return [h, s, v];
    },

    hsvToRgb(h: number, s: number, v: number): [r: number, g: number, b: number] {
        let r = 0, g = 0, b = 0;

        let i = Math.floor(h * 6);
        let f = h * 6 - i;
        let p = v * (1 - s);
        let q = v * (1 - f * s);
        let t = v * (1 - (1 - f) * s);

        switch (i % 6) {
            case 0: r = v, g = t, b = p; break;
            case 1: r = q, g = v, b = p; break;
            case 2: r = p, g = v, b = t; break;
            case 3: r = p, g = q, b = v; break;
            case 4: r = t, g = p, b = v; break;
            case 5: r = v, g = p, b = q; break;
        }

        return [Math.round(r * 255), Math.round(g * 255), Math.round(b * 255)];
    },

    createUuid() {
        return crypto.randomUUID();
        
        // const chars = "0123456789abcdef".split("");
        // const result = <string[]>[];
        // for (let i = 0; i < 16; i++) {
        //     for (let j = 0; j < 2; j++) {
        //         result.push(chars[Math.floor(Math.random() * chars.length)]);
        //     }

        //     if ([4, 6, 8, 10].includes(i + 1)) {
        //         result.push("-");
        //     }
        // }

        // return result.join("");
    },

    delay(millis: number): Promise<void> {
        return new Promise(resolve => {
            setTimeout(resolve, millis);
        });
    },

    parseMarkdown(md: string): Root {
        const productNamePattern = /{{\s+PRODUCT_NAME\s+}}/g;
        return unified()
            .use(remarkParse)
            .use(remarkCjkFriendly)
            .use(remarkGfm)
            .use(remarkDiscord)
            .use(remarkCallout)
            .parse(md.replace(productNamePattern, PRODUCT_NAME));
    },

    commentToPlainText(comment: MofuComment): string {
        const plainText = comment.data.renderers.map(r => { 
            switch (r.type) {
                case "text":
                    return r.content;
                case "emote":
                    return r.name;
                case "mention":
                    return "@" + r.content;
                case "url":
                    return r.content;
                case "twitchCheermote":
                    return `${r.type}${r.bits}`;
                default:
                    return "";
            }
        }).join("");

        return plainText;
    }
};