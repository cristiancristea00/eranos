// A plugin of TypeDoc, named in typedoc.json. TypeDoc 0.28 decides which directories to enter with a method that
// minimatch 11 removed, and no release of minimatch 10 is without known vulnerabilities, so the plugin puts the method
// back, over the public option that replaced it. It goes when TypeDoc asks for minimatch 11 itself.

import { Minimatch } from 'minimatch';

/** Puts the method back; TypeDoc calls this before it looks for the entry points. */
export function load() {
    // TypeDoc asks once for each row of a pattern whether the files under a directory can match it. The answer here is
    // for the whole pattern, so every row gets the same one and TypeDoc's `some` is unchanged. With `flipNegate`, a
    // pattern that starts with `!` is compared as the rows were, without the negation.
    Minimatch.prototype.matchOne = function matchOne(directory) {
        const { pattern } = this;

        return new Minimatch(pattern, { flipNegate: true, partial: true }).match(directory.join('/'));
    };
}
