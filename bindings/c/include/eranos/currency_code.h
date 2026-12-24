/// @file eranos/currency_code.h
/// The currencies of the ISO 4217 list, with what the library knows of each.

#ifndef ERANOS_CURRENCY_CODE_H
#define ERANOS_CURRENCY_CODE_H

#include "EranosCurrency.h"
#include "EranosCurrencyList.h"
#include "eranos/detail.h"
#include "eranos/text.h"

#include <stddef.h>
#include <stdint.h>

/// A currency of the ISO 4217 list, with what the library knows of it.
typedef struct EranosCurrency EranosCurrency;

/// The ISO 4217 code.
///
/// @param currency The currency
/// @param code Receives the ISO 4217 code, replacing what it held
static inline void eranosCurrencyCode(EranosCurrency const *const currency, EranosText *const code) {
    eranosDetailClear(code);
    EranosCurrency_code(currency, code);
    eranosDetailFinish(code);
}

/// The English name.
///
/// @param currency The currency
/// @param name Receives the English name, replacing what it held
static inline void eranosCurrencyName(EranosCurrency const *const currency, EranosText *const name) {
    eranosDetailClear(name);
    EranosCurrency_name(currency, name);
    eranosDetailFinish(name);
}

/// The ISO 4217 numeric code.
///
/// @param currency The currency
/// @return The ISO 4217 numeric code
[[nodiscard]] static inline int32_t eranosCurrencyNumericCode(EranosCurrency const *const currency) { return EranosCurrency_numeric_code(currency); }

/// How many decimal places its amounts have.
///
/// @param currency The currency
/// @return How many decimal places its amounts have
[[nodiscard]] static inline uint8_t eranosCurrencyDecimalPlaces(EranosCurrency const *const currency) {
    return EranosCurrency_decimal_places(currency);
}

/// The currency of the ISO 4217 code `code`.
///
/// @param code The ISO 4217 code, as UTF-8 ended by a NUL; nullptr reads as empty text
/// @param currency Receives the currency on success, which the caller destroys, and nullptr on failure
/// @return nullptr on success, or the error, which the caller destroys with eranosErrorDestroy: one of the kind ERANOS_ERROR_KIND_MONEY for a code
///   the library does not list, and of the kind ERANOS_ERROR_KIND_INVALID_TEXT for text that is not UTF-8
[[nodiscard]] static inline EranosError *eranosCurrencyOf(char const *const code, EranosCurrency **const currency) {
    EranosCurrency_of_result const result = EranosCurrency_of(eranosDetailView(code));
    *currency = result.is_ok ? result.ok : nullptr;

    return eranosDetailErrorOf(result.is_ok, &result.err);
}

/// Destroys @p currency; destroying nullptr does nothing, as free() does.
///
/// @param currency The currency, which no call uses after this one, or nullptr
static inline void eranosCurrencyDestroy(EranosCurrency *const currency) {
    if (nullptr != currency) {
        EranosCurrency_destroy(currency);
    }
}

/// The currencies of the ISO 4217 list.
typedef struct EranosCurrencyList EranosCurrencyList;

/// How many currencies the list holds.
///
/// @param list The list of currencies
/// @return The result
[[nodiscard]] static inline size_t eranosCurrencyListLength(EranosCurrencyList const *const list) { return EranosCurrencyList_len(list); }

/// Whether the list holds no currency.
///
/// @param list The list of currencies
/// @return Whether it holds none
[[nodiscard]] static inline bool eranosCurrencyListIsEmpty(EranosCurrencyList const *const list) { return EranosCurrencyList_is_empty(list); }

/// A copy of the currency at `index`, absent past the end.
///
/// @param list The list of currencies
/// @param index The index
/// @return A copy of the element at @p index, which the caller destroys, or nullptr past the end
[[nodiscard]] static inline EranosCurrency *eranosCurrencyListGet(EranosCurrencyList const *const list, size_t const index) {
    return EranosCurrency_copy(EranosCurrencyList_get(list, index));
}

/// Every currency of the ISO 4217 list that the library knows, by code.
///
/// @return The list of currencies, which the caller destroys
[[nodiscard]] static inline EranosCurrencyList *eranosCurrencyListAll(void) { return EranosCurrencyList_all(); }

/// Destroys @p list; destroying nullptr does nothing, as free() does.
///
/// @param list The list of currencies, which no call uses after this one, or nullptr
static inline void eranosCurrencyListDestroy(EranosCurrencyList *const list) {
    if (nullptr != list) {
        EranosCurrencyList_destroy(list);
    }
}

#endif // ERANOS_CURRENCY_CODE_H
