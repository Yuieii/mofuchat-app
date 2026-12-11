import { Processor } from "unified";
import { TokenizeContext, State, Effects, Extension as MicromarkExtension, Code } from "micromark-util-types"
import { Extension as FromMarkdownExtension } from "mdast-util-from-markdown";
import { codes, types } from "micromark-util-symbol";
import { markdownLineEnding, markdownSpace } from "micromark-util-character";

export default function remarkDiscord(this: Processor) {
    const data = this.data();

    const microtaskExtensions = data.micromarkExtensions ?? (data.micromarkExtensions = []);
    const fromMarkdownExtensions = data.fromMarkdownExtensions ?? (data.fromMarkdownExtensions = []);

    microtaskExtensions.push(
        spoilerSyntax(), spoilerBlockSyntax(),
        subtextSyntax(),
    );

    fromMarkdownExtensions.push(
        spoilerFromMarkdown(),
        subtextFromMarkdown(),
    );
}

declare module "micromark-util-types" {
    interface TokenTypeMap {
        spoiler: "spoiler",
        spoilerMarker: "spoilerMarker",
        spoilerPeek: "spoilerPeek",
        subtext: "subtext";
        subtextSequence: "subtextSequence";
        subtextWhitespace: "subtextWhitespace";
        subtextContent: "subtextContent";
    }
}

declare module "mdast" {
    interface Spoiler {
        type: "spoiler";
        children: RootContent[];
    }

    interface SubText {
        type: "subtext",
        children: RootContent[];
    }

    interface RootContentMap {
        spoiler: Spoiler;
        subtext: SubText;
    }
}

function spoilerSyntax(): MicromarkExtension {
    return {
        text: {
            [codes.verticalBar]: {
                tokenize: tokenizeSpoiler
            },
        },
    };

    function tokenizeSpoiler(effects: Effects, ok: State, nok: State): State {
        let size = 0;
        return start;

        function start(code: Code) {
            if (code !== codes.verticalBar) {
                return nok(code);
            }

            effects.enter("spoiler");
            effects.enter("spoilerMarker");
            return open(code);
        }

        function open(code: Code) {
            if (code === codes.verticalBar) {
                effects.consume(code);
                size++;
                return open;
            }

            if (size !== 2) {
                return nok(code);
            }

            effects.exit("spoilerMarker");
            effects.enter(types.chunkText, {
                contentType: "text"
            });
            return inside(code);
        }

        function inside(code: Code) {
            const nokCodes: Code[] = [codes.eof, codes.carriageReturn, codes.lineFeed];
            if (nokCodes.includes(code)) {
                return nok(code);
            }

            if (code === codes.verticalBar) {
                return effects.check(
                    { tokenize: peekClose, partial: true },
                    close,
                    consumeSingleBar,
                )(code);
            }

            effects.consume(code);
            return inside;
        }

        function peekClose(effects: Effects, ok: State, nok: State): State {
            let count = 0;
            return step;

            function step(code: Code) {
                if (code === codes.verticalBar) {
                    effects.consume(code);
                    count++;
                    return count === 2 ? ok : step;
                }

                return nok(code);
            }
        }

        function consumeSingleBar(code: Code) {
            effects.consume(code);
            return inside;
        }

        function close(code: Code) {
            effects.exit(types.chunkText);
            effects.enter("spoilerMarker");
            effects.consume(code);
            return closeSecond;
        }

        function closeSecond(code: Code) {
            effects.consume(code);
            effects.exit("spoilerMarker");
            effects.exit("spoiler");
            return ok;
        }
    }
}

function spoilerBlockSyntax(): MicromarkExtension {
    return {
        document: {
            [codes.verticalBar]: {
                name: "spoilerBlock",
                tokenize: tokenizeSpoilerStart,
                continuation: {
                    tokenize: tokenizeSpoilerContinuation,
                },
                exit: exitSpoilerBlock,
            },
        },
    };

    function tokenizeSpoilerStart(this: TokenizeContext, effects: Effects, ok: State, nok: State): State {
        const self = this;
        let size = 0;
        return start;

        function start(code: Code) {
            if (code !== codes.verticalBar) {
                return nok(code);
            }
            effects.enter("spoiler");
            effects.enter("spoilerMarker");
            return openFence(code);
        }

        function openFence(code: Code) {
            if (code === codes.verticalBar) {
                effects.consume(code);
                size++;
                return openFence;
            }
            if (size !== 2) {
                return nok(code);
            }
            effects.exit("spoilerMarker");

            return effects.check(
                { tokenize: hasInlineCloseOnSameLine, partial: true },
                nok,
                openSuccess
            )(code);
        }

        function openSuccess(code: Code) {
            self.containerState && (self.containerState.open = true);
            return ok(code);
        }
    }

    function hasInlineCloseOnSameLine(effects: Effects, ok: State, nok: State): State {
        return start;

        function start(code: Code) {
            effects.enter("spoilerPeek");
            return scan(code);
        }

        function scan(code: Code) {
            if (code === codes.eof || markdownLineEnding(code)) {
                return nok(code);
            }

            if (code === codes.verticalBar) {
                effects.consume(code);
                return secondBar;
            }

            effects.consume(code);
            return scan;
        }

        function secondBar(code: Code): State | undefined {
            if (code === codes.verticalBar) {
                effects.consume(code);
                effects.exit("spoilerPeek");
                return ok;
            }
            return scan(code);
        }
    }

    function tokenizeSpoilerContinuation(this: TokenizeContext, effects: Effects, ok: State, nok: State): State {
        const self = this;
        return start;

        function start(code: Code) {
            if (!(self.containerState?.open ?? false)) {
                return nok(code);
            }

            if (code === codes.verticalBar) {
                return effects.check(
                    { tokenize: peekCloseFence, partial: true },
                    consumeCloseLine,
                    ok
                )(code);
            }

            return ok(code);
        }

        function consumeCloseLine(code: Code) {
            effects.enter("spoilerMarker");
            effects.consume(code);
            return consumeSecondBar;
        }

        function consumeSecondBar(code: Code) {
            effects.consume(code);
            effects.exit("spoilerMarker");
            return afterCloseSpace;
        }

        function afterCloseSpace(code: Code) {
            if (markdownSpace(code)) {
                effects.enter(types.whitespace);
                return closeSpace(code);
            }

            self.containerState && (self.containerState.open = false);
            return ok(code);
        }

        function closeSpace(code: Code): State | undefined {
            if (markdownSpace(code)) {
                effects.consume(code);
                return closeSpace;
            }

            effects.exit(types.whitespace);
            return afterCloseSpace(code);
        }
    }

    function exitSpoilerBlock(effects: Effects): undefined {
        effects.exit("spoiler");
    }

    function peekCloseFence(effects: Effects, ok: State, nok: State): State {
        let count = 0;
        return start;

        function start(code: Code) {
            effects.enter("spoilerPeek");
            return bar(code);
        }

        function bar(code: Code) {
            if (code === codes.verticalBar) {
                effects.consume(code);
                count++;
                return count === 2 ? trailing : bar;
            }
            return nok(code);
        }

        function trailing(code: Code) {
            if (markdownSpace(code)) {
                effects.consume(code);
                return trailing;
            }

            if (code === codes.eof || markdownLineEnding(code)) {
                effects.exit("spoilerPeek");
                return ok(code);
            }

            return nok(code);
        }
    }
}

function spoilerFromMarkdown(): FromMarkdownExtension {
    return {
        enter: {
            spoiler(token) {
                this.enter(
                    {
                        type: "spoiler",
                        children: [],
                    },
                    token
                );
            }
        },

        exit: {
            spoiler(token) {
                this.exit(token);
            }
        }
    };
}

function subtextSyntax(): MicromarkExtension {
    return {
        flow: {
            [codes.dash]: {
                name: "subtext",
                tokenize(effects, ok, nok) { 
                    let hasSpace = false;
                    return start;

                    function start(code: Code) {
                        if (code != codes.dash) {
                            return nok(code);
                        }

                        effects.enter("subtext");
                        effects.enter("subtextSequence");
                        effects.consume(code);
                        return hash;
                    }

                    function hash(code: Code) {
                        if (code != codes.numberSign) {
                            return nok(code);
                        }

                        effects.consume(code);
                        effects.exit("subtextSequence");
                        return afterHash;
                    }

                    function afterHash(code: Code) {
                        const lineEnd: Code[] = [codes.carriageReturn, codes.lineFeed, codes.carriageReturnLineFeed];
                        if (lineEnd.includes(code)) {
                            effects.consume(code);
                            effects.exit("subtext");
                            return ok;
                        }

                        if (code === codes.eof) {
                            effects.exit("subtext");
                            return ok;
                        }

                        if (!markdownSpace(code)) {
                            return nok(code);
                        }

                        effects.enter("subtextSequence");
                        effects.consume(code);
                        return whitespace;
                    }

                    function whitespace(code: Code) {
                        if (markdownSpace(code)) {
                            effects.consume(code);
                            return whitespace;
                        }

                        effects.exit("subtextSequence");

                        const lineEnd: Code[] = [codes.carriageReturn, codes.lineFeed, codes.carriageReturnLineFeed];
                        if (lineEnd.includes(code)) {
                            effects.consume(code);
                            effects.exit("subtext");
                            return ok;
                        } 

                        if (code === codes.eof) {
                            effects.exit("subtext");
                            return ok;
                        }

                        effects.enter("subtextContent");
                        effects.enter(types.chunkText, {
                            contentType: "text"
                        });
                        effects.consume(code);
                        return content;
                    }

                    function content(code: Code) {
                        const lineEnd: Code[] = [codes.eof, codes.carriageReturn, codes.lineFeed, codes.carriageReturnLineFeed];
                        if (lineEnd.includes(code)) {
                            effects.exit(types.chunkText);
                            effects.exit("subtextContent");
                            effects.exit("subtext");
                            return ok(code);
                        }

                        effects.consume(code);
                        return content;
                    }
                },
            },
        },
    }
}

function subtextFromMarkdown(): FromMarkdownExtension {
    return {
        enter: {
            subtext(token) {
                this.enter({
                    type: "subtext",
                    children: []
                }, token);
            },
        },
        exit: {
            subtext(token) { 
                this.exit(token);
            },
        },
    }
}