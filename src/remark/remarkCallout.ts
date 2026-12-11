import { Processor } from "unified";
import { Blockquote, Callout, RootContent } from "mdast";

declare module "mdast" {
    interface Callout extends Omit<Blockquote, "type"> {
        type: "callout";
        calloutType: string;
        title?: string;
    }

    interface RootContentMap {
        callout: Callout;
    }
}

export function remarkCallout(this: Processor) {
    const data = this.data();

    const fromMarkdownExtensions = data.fromMarkdownExtensions ?? (data.fromMarkdownExtensions = []);

    fromMarkdownExtensions.push({
        exit: {
            blockQuote(token) {
                const node = this.stack[this.stack.length - 1] as Blockquote;
                this.exit(token);
                
                const firstParagraph = node.children?.[0];
                if (!firstParagraph || firstParagraph.type !== "paragraph") return;

                const firstChild = firstParagraph.children?.[0];
                if (!firstChild || firstChild.type !== "text") return;

                const match = firstChild.value.match(/^\[!([A-Za-z0-9]+)\](?:[ \t]+([^\r\n]+))?(?:\r?\n|\s+)?/);
                if (!match) return;

                const type = match[1].toLowerCase();
                const title = match[2]?.trim() || null;

                firstChild.value = firstChild.value.slice(match[0].length);

                if (firstChild.value === "") {
                    firstParagraph.children.shift();
                    if (firstParagraph.children[0]?.type === "break") {
                        firstParagraph.children.shift();
                    }
                }

                if (firstParagraph.children.length === 0) {
                    node.children.shift();
                }

                const n = node as unknown as Callout;
                n.type = "callout";
                n.calloutType = type;
                if (title) {
                    n.title = title;
                }
            }
        }
    });
}