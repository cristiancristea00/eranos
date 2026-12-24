/**
 * The currencies an amount can be in.
 *
 * @packageDocumentation
 */

import { calling } from './converting.js';
import * as internal from './internal/eranos.js';

/**
 * A currency with minor units, as ISO 4217 lists it: the only currencies an amount can be in.
 *
 * Look one up by its code with {@link CurrencyCode.of}, or pick one from {@link CurrencyCode.all}. The layer reads the library's
 * list once and keeps one object per currency, which every lookup, amount, failure, and group returns, so currencies compare
 * with `===`.
 */
export class CurrencyCode {
    /** Every currency under its numeric code, as which it crosses, by code; read from the library on the first use. */
    private static listed: ReadonlyMap<number, CurrencyCode> | undefined;

    private constructor(
        /** The three-letter code: "EUR". */
        readonly code: string,
        /** The English name: "Euro". */
        readonly name: string,
        /** The three-digit numeric code: 978 for the euro. */
        readonly numericCode: number,
        /** How many decimal places its minor unit has: 2 for the euro, 0 for the yen. */
        readonly decimalPlaces: number,
    ) {}

    /**
     * Every currency with minor units, by code.
     *
     * @returns The currencies
     */
    static all(): readonly CurrencyCode[] {
        return [...CurrencyCode.byNumericCode().values()];
    }

    /**
     * The currency with the ISO 4217 code `code`.
     *
     * @param code - The three-letter code: "EUR"
     * @returns The currency
     * @throws {@link MoneyError} with the failure `unknownCurrency` for a code that names no currency with minor units
     */
    static of(code: string): CurrencyCode {
        return CurrencyCode.converted(calling(() => internal.currencyParse(code)));
    }

    /**
     * The currency that crosses as `numericCode`, the numeric code of one of the library's currencies.
     *
     * @internal
     */
    static converted(numericCode: number): CurrencyCode {
        const currency = CurrencyCode.byNumericCode().get(numericCode);

        if (undefined === currency) {
            throw new TypeError(`no currency has the numeric code ${String(numericCode)}`);
        }

        return currency;
    }

    /** Every currency under its numeric code, read from the library once, since the module loads after this one does. */
    private static byNumericCode(): ReadonlyMap<number, CurrencyCode> {
        CurrencyCode.listed ??= new Map(
            internal
                .currencies()
                .map(({ code, name, numericCode, decimalPlaces }) => [numericCode, new CurrencyCode(code, name, numericCode, decimalPlaces)]),
        );

        return CurrencyCode.listed;
    }

    /**
     * The code.
     *
     * @returns The code: "EUR"
     */
    toString(): string {
        return this.code;
    }
}
