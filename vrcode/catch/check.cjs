const assert = require("node:assert");
const page = require("./out/vrcode_catch.js");
assert.equal(page.caught(1), false);
assert.equal(page.caught(7), true);
assert.throws(() => page.escapes());
assert.equal(page.caught(8), true, "the module still works after a panic reached JavaScript");
assert.equal(page.dropped(), 4, "unwinding runs the drops");
console.log("caught");
