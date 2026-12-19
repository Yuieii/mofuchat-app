const content = Deno.readTextFileSync("./public/changelogs/zh-Hant.md").replace(/\r\n/g, "\n");
const targetTag = Deno.env.get("RELEASE_TAG");

const blocks = [...content.matchAll(/```md mofu-release\n([\s\(\S\)]*?)\n```/g)].map(
  (m) => m[1].trim()
);

const notes = (targetTag
  ? blocks.find((b) => b.startsWith(`# ${targetTag}\n`))
    : blocks[0]) ?? "";
  
const bodyOnly = notes
  .replace(/^#+\s*v?\d+\.\d+\.\d+[^\n]*\r?\n+/, "")
  .replace(/{{\s+PRODUCT_NAME\s+}}/g, "MofuChat")
  .trim();

const githubOutput = Deno.env.get("GITHUB_OUTPUT");
if (githubOutput) {
  Deno.writeTextFileSync(
    githubOutput,
    `text<<CHANGELOG_EOF\n${bodyOnly}\nCHANGELOG_EOF\n`,
    { append: true }
  );
}

console.log(bodyOnly);