require("esbuild").buildSync({
  entryPoints: ["auth.js"],
  bundle: true,
  outfile: "bundle.js",
  minify: true,
  legalComments: "eof",
  platform: "browser",
  target: "es2020",
  format: "iife",
});
