/// @file eranos/members.h
/// The members of a group and the accounts they can be paid into.

#ifndef ERANOS_MEMBERS_H
#define ERANOS_MEMBERS_H

#include "EranosMember.h"
#include "EranosMemberList.h"
#include "EranosPaymentAccount.h"
#include "EranosPaymentAccountDetails.h"
#include "EranosPaymentAccountDetailsKind.h"
#include "EranosPaymentAccountList.h"
#include "eranos/contact.h"
#include "eranos/detail.h"
#include "eranos/identifiers.h"
#include "eranos/text.h"

#include <stddef.h>

/// The kind of a account details. The values of EranosPaymentAccountDetailsKind, by the names of the C layer.
typedef enum EranosPaymentAccountDetailsKind EranosPaymentAccountDetailsKind;

/// A bank account.
static constexpr EranosPaymentAccountDetailsKind ERANOS_PAYMENT_ACCOUNT_DETAILS_KIND_IBAN = EranosPaymentAccountDetailsKind_Iban;
/// A username in a payment app.
static constexpr EranosPaymentAccountDetailsKind ERANOS_PAYMENT_ACCOUNT_DETAILS_KIND_USERNAME = EranosPaymentAccountDetailsKind_Username;

/// An account a member can be paid into.
typedef struct EranosPaymentAccount EranosPaymentAccount;

/// A new account of its required fields; every other field starts absent, empty, or at its default.
///
/// @param name The label, as UTF-8 ended by a NUL; nullptr reads as empty text
/// @param details The IBAN or the username
/// @param account Receives the account on success, which the caller destroys, and nullptr on failure
/// @return nullptr on success, or the error, which the caller destroys with eranosErrorDestroy: one of the kind ERANOS_ERROR_KIND_INVALID_TEXT for
///   text that is not UTF-8
[[nodiscard]] static inline EranosError *eranosPaymentAccountCreate(char const *const name, EranosPaymentAccountDetails const *const details,
                                                                    EranosPaymentAccount **const account) {
    EranosPaymentAccount_create_result const result = EranosPaymentAccount_create(eranosDetailView(name), details);
    *account = result.is_ok ? result.ok : nullptr;

    return eranosDetailErrorOf(result.is_ok, &result.err);
}

/// The label.
///
/// @param account The account
/// @param name Receives the label, replacing what it held
static inline void eranosPaymentAccountName(EranosPaymentAccount const *const account, EranosText *const name) {
    eranosDetailClear(name);
    EranosPaymentAccount_name(account, name);
    eranosDetailFinish(name);
}

/// Sets the label.
///
/// @param account The account
/// @param name The label, as UTF-8 ended by a NUL; nullptr reads as empty text
/// @return nullptr on success, or the error, which the caller destroys with eranosErrorDestroy: one of the kind ERANOS_ERROR_KIND_INVALID_TEXT for
///   text that is not UTF-8
[[nodiscard]] static inline EranosError *eranosPaymentAccountSetName(EranosPaymentAccount *const account, char const *const name) {
    EranosPaymentAccount_set_name_result const result = EranosPaymentAccount_set_name(account, eranosDetailView(name));

    return eranosDetailErrorOf(result.is_ok, &result.err);
}

/// The IBAN or the username.
///
/// @param account The account
/// @return A copy of the value, which the caller destroys
[[nodiscard]] static inline EranosPaymentAccountDetails *eranosPaymentAccountDetails(EranosPaymentAccount const *const account) {
    return EranosPaymentAccountDetails_copy(EranosPaymentAccount_details(account));
}

/// Sets the IBAN or the username.
///
/// @param account The account
/// @param details The IBAN or the username
static inline void eranosPaymentAccountSetDetails(EranosPaymentAccount *const account, EranosPaymentAccountDetails const *const details) {
    EranosPaymentAccount_set_details(account, details);
}

/// Destroys @p account; destroying nullptr does nothing, as free() does.
///
/// @param account The account, which no call uses after this one, or nullptr
static inline void eranosPaymentAccountDestroy(EranosPaymentAccount *const account) {
    if (nullptr != account) {
        EranosPaymentAccount_destroy(account);
    }
}

/// Where an account is: a bank account or a username in a payment app.
typedef struct EranosPaymentAccountDetails EranosPaymentAccountDetails;

/// A bank account. The library parses the IBAN, which it writes without spaces and in capitals, and fills its country code.
///
/// @param iban The account's IBAN, as UTF-8 ended by a NUL; nullptr reads as empty text
/// @param accountDetails Receives the account details on success, which the caller destroys, and nullptr on failure
/// @return nullptr on success, or the error, which the caller destroys with eranosErrorDestroy: one of the kind ERANOS_ERROR_KIND_PAYMENT_ACCOUNT for
///   text that is not an IBAN, and of the kind ERANOS_ERROR_KIND_INVALID_TEXT for text that is not UTF-8
[[nodiscard]] static inline EranosError *eranosPaymentAccountDetailsCreateIban(char const *const iban,
                                                                               EranosPaymentAccountDetails **const accountDetails) {
    EranosPaymentAccountDetails_create_iban_result const result = EranosPaymentAccountDetails_create_iban(eranosDetailView(iban));
    *accountDetails = result.is_ok ? result.ok : nullptr;

    return eranosDetailErrorOf(result.is_ok, &result.err);
}

/// A username in a payment app.
///
/// @param username The username, as UTF-8 ended by a NUL; nullptr reads as empty text
/// @param accountDetails Receives the account details on success, which the caller destroys, and nullptr on failure
/// @return nullptr on success, or the error, which the caller destroys with eranosErrorDestroy: one of the kind ERANOS_ERROR_KIND_INVALID_TEXT for
///   text that is not UTF-8
[[nodiscard]] static inline EranosError *eranosPaymentAccountDetailsCreateUsername(char const *const username,
                                                                                   EranosPaymentAccountDetails **const accountDetails) {
    EranosPaymentAccountDetails_create_username_result const result = EranosPaymentAccountDetails_create_username(eranosDetailView(username));
    *accountDetails = result.is_ok ? result.ok : nullptr;

    return eranosDetailErrorOf(result.is_ok, &result.err);
}

/// Which kind of account details it is.
///
/// @param accountDetails The account details
/// @return The result
[[nodiscard]] static inline EranosPaymentAccountDetailsKind eranosPaymentAccountDetailsKind(EranosPaymentAccountDetails const *const accountDetails) {
    return EranosPaymentAccountDetails_kind(accountDetails);
}

/// The account's IBAN, without spaces, in capitals: "RO49AAAA1B31007593840000". Present in the kind ERANOS_PAYMENT_ACCOUNT_DETAILS_KIND_IBAN alone.
/// Writes it, if present; absent otherwise.
///
/// @param accountDetails The account details
/// @param iban Receives the account's IBAN, replacing what it held
/// @return Whether there is one
[[nodiscard]] static inline bool eranosPaymentAccountDetailsIban(EranosPaymentAccountDetails const *const accountDetails, EranosText *const iban) {
    eranosDetailClear(iban);
    bool const present = EranosPaymentAccountDetails_iban(accountDetails, iban).is_ok;
    eranosDetailFinish(iban);

    return present;
}

/// The two-letter code of the IBAN's country: "RO". Present in the kind ERANOS_PAYMENT_ACCOUNT_DETAILS_KIND_IBAN alone. Writes it, if present; absent
/// otherwise.
///
/// @param accountDetails The account details
/// @param countryCode Receives the country code, replacing what it held
/// @return Whether there is one
[[nodiscard]] static inline bool eranosPaymentAccountDetailsCountryCode(EranosPaymentAccountDetails const *const accountDetails,
                                                                        EranosText *const countryCode) {
    eranosDetailClear(countryCode);
    bool const present = EranosPaymentAccountDetails_country_code(accountDetails, countryCode).is_ok;
    eranosDetailFinish(countryCode);

    return present;
}

/// The username. Present in the kind ERANOS_PAYMENT_ACCOUNT_DETAILS_KIND_USERNAME alone. Writes it, if present; absent otherwise.
///
/// @param accountDetails The account details
/// @param username Receives the username, replacing what it held
/// @return Whether there is one
[[nodiscard]] static inline bool eranosPaymentAccountDetailsUsername(EranosPaymentAccountDetails const *const accountDetails,
                                                                     EranosText *const username) {
    eranosDetailClear(username);
    bool const present = EranosPaymentAccountDetails_username(accountDetails, username).is_ok;
    eranosDetailFinish(username);

    return present;
}

/// Destroys @p accountDetails; destroying nullptr does nothing, as free() does.
///
/// @param accountDetails The account details, which no call uses after this one, or nullptr
static inline void eranosPaymentAccountDetailsDestroy(EranosPaymentAccountDetails *const accountDetails) {
    if (nullptr != accountDetails) {
        EranosPaymentAccountDetails_destroy(accountDetails);
    }
}

/// A list of account records.
typedef struct EranosPaymentAccountList EranosPaymentAccountList;

/// An empty list.
///
/// @return The account list, which the caller destroys
[[nodiscard]] static inline EranosPaymentAccountList *eranosPaymentAccountListCreate(void) { return EranosPaymentAccountList_create(); }

/// Adds a copy of `element` at the end.
///
/// @param list The account list
/// @param element The element
static inline void eranosPaymentAccountListPush(EranosPaymentAccountList *const list, EranosPaymentAccount const *const element) {
    EranosPaymentAccountList_push(list, element);
}

/// How many records the list holds.
///
/// @param list The account list
/// @return The result
[[nodiscard]] static inline size_t eranosPaymentAccountListLength(EranosPaymentAccountList const *const list) {
    return EranosPaymentAccountList_len(list);
}

/// Whether the list holds no record.
///
/// @param list The account list
/// @return Whether it holds none
[[nodiscard]] static inline bool eranosPaymentAccountListIsEmpty(EranosPaymentAccountList const *const list) {
    return EranosPaymentAccountList_is_empty(list);
}

/// A copy of the record at `index`, absent past the end.
///
/// @param list The account list
/// @param index The index
/// @return A copy of the element at @p index, which the caller destroys, or nullptr past the end
[[nodiscard]] static inline EranosPaymentAccount *eranosPaymentAccountListGet(EranosPaymentAccountList const *const list, size_t const index) {
    return EranosPaymentAccount_copy(EranosPaymentAccountList_get(list, index));
}

/// Destroys @p list; destroying nullptr does nothing, as free() does.
///
/// @param list The account list, which no call uses after this one, or nullptr
static inline void eranosPaymentAccountListDestroy(EranosPaymentAccountList *const list) {
    if (nullptr != list) {
        EranosPaymentAccountList_destroy(list);
    }
}

/// A member of the group.
typedef struct EranosMember EranosMember;

/// A new member of its required fields under the identifier @p id, such as the key an app's own store gives the member; every other field starts
/// absent, empty, or at its default. eranosMemberCreate() generates the identifier instead.
///
/// @param id The identifier, which the app gives: its own, or one eranosIdentifierGenerate() writes, as UTF-8 ended by a NUL; nullptr reads as empty
///   text
/// @param firstName The first name, as UTF-8 ended by a NUL; nullptr reads as empty text
/// @param member Receives the member on success, which the caller destroys, and nullptr on failure
/// @return nullptr on success, or the error, which the caller destroys with eranosErrorDestroy: one of the kind ERANOS_ERROR_KIND_INVALID_TEXT for
///   text that is not UTF-8
[[nodiscard]] static inline EranosError *eranosMemberCreateWithId(char const *const id, char const *const firstName, EranosMember **const member) {
    EranosMember_create_result const result = EranosMember_create(eranosDetailView(id), eranosDetailView(firstName));
    *member = result.is_ok ? result.ok : nullptr;

    return eranosDetailErrorOf(result.is_ok, &result.err);
}

/// A new member of its required fields under an identifier generated when it is called, which eranosMemberCreateWithId() takes instead; every other
/// field starts absent, empty, or at its default.
///
/// @param firstName The first name, as UTF-8 ended by a NUL; nullptr reads as empty text
/// @param member Receives the member on success, which the caller destroys, and nullptr on failure
/// @return nullptr on success, or the error, which the caller destroys with eranosErrorDestroy: one of the kind ERANOS_ERROR_KIND_INVALID_TEXT for
///   text that is not UTF-8
[[nodiscard]] static inline EranosError *eranosMemberCreate(char const *const firstName, EranosMember **const member) {
    EranosText *const id = eranosTextCreate();
    eranosIdentifierGenerate(id);

    EranosError *const error = eranosMemberCreateWithId(eranosTextData(id), firstName, member);
    eranosTextDestroy(id);

    return error;
}

/// The identifier, which the app gives: its own, or one eranosIdentifierGenerate() writes.
///
/// @param member The member
/// @param id Receives the identifier, replacing what it held
static inline void eranosMemberId(EranosMember const *const member, EranosText *const id) {
    eranosDetailClear(id);
    EranosMember_id(member, id);
    eranosDetailFinish(id);
}

/// Sets the identifier, which the app gives: its own, or one eranosIdentifierGenerate() writes.
///
/// @param member The member
/// @param id The identifier, as UTF-8 ended by a NUL; nullptr reads as empty text
/// @return nullptr on success, or the error, which the caller destroys with eranosErrorDestroy: one of the kind ERANOS_ERROR_KIND_INVALID_TEXT for
///   text that is not UTF-8
[[nodiscard]] static inline EranosError *eranosMemberSetId(EranosMember *const member, char const *const id) {
    EranosMember_set_id_result const result = EranosMember_set_id(member, eranosDetailView(id));

    return eranosDetailErrorOf(result.is_ok, &result.err);
}

/// The first name.
///
/// @param member The member
/// @param firstName Receives the first name, replacing what it held
static inline void eranosMemberFirstName(EranosMember const *const member, EranosText *const firstName) {
    eranosDetailClear(firstName);
    EranosMember_first_name(member, firstName);
    eranosDetailFinish(firstName);
}

/// Sets the first name.
///
/// @param member The member
/// @param firstName The first name, as UTF-8 ended by a NUL; nullptr reads as empty text
/// @return nullptr on success, or the error, which the caller destroys with eranosErrorDestroy: one of the kind ERANOS_ERROR_KIND_INVALID_TEXT for
///   text that is not UTF-8
[[nodiscard]] static inline EranosError *eranosMemberSetFirstName(EranosMember *const member, char const *const firstName) {
    EranosMember_set_first_name_result const result = EranosMember_set_first_name(member, eranosDetailView(firstName));

    return eranosDetailErrorOf(result.is_ok, &result.err);
}

/// The last name. Writes it, if present; absent otherwise.
///
/// @param member The member
/// @param lastName Receives the last name, replacing what it held
/// @return Whether there is one
[[nodiscard]] static inline bool eranosMemberLastName(EranosMember const *const member, EranosText *const lastName) {
    eranosDetailClear(lastName);
    bool const present = EranosMember_last_name(member, lastName).is_ok;
    eranosDetailFinish(lastName);

    return present;
}

/// Sets the last name.
///
/// @param member The member
/// @param lastName The last name, as UTF-8 ended by a NUL; nullptr reads as empty text
/// @return nullptr on success, or the error, which the caller destroys with eranosErrorDestroy: one of the kind ERANOS_ERROR_KIND_INVALID_TEXT for
///   text that is not UTF-8
[[nodiscard]] static inline EranosError *eranosMemberSetLastName(EranosMember *const member, char const *const lastName) {
    EranosMember_set_last_name_result const result = EranosMember_set_last_name(member, eranosDetailView(lastName));

    return eranosDetailErrorOf(result.is_ok, &result.err);
}

/// Clears the last name.
///
/// @param member The member
static inline void eranosMemberClearLastName(EranosMember *const member) { EranosMember_clear_last_name(member); }

/// The email address. Writes it, if present; absent otherwise.
///
/// @param member The member
/// @param email Receives the email address, replacing what it held
/// @return Whether there is one
[[nodiscard]] static inline bool eranosMemberEmail(EranosMember const *const member, EranosText *const email) {
    eranosDetailClear(email);
    bool const present = EranosMember_email(member, email).is_ok;
    eranosDetailFinish(email);

    return present;
}

/// Sets the email address.
///
/// @param member The member
/// @param email The email address, as UTF-8 ended by a NUL; nullptr reads as empty text
/// @return nullptr on success, or the error, which the caller destroys with eranosErrorDestroy: one of the kind ERANOS_ERROR_KIND_INVALID_TEXT for
///   text that is not UTF-8
[[nodiscard]] static inline EranosError *eranosMemberSetEmail(EranosMember *const member, char const *const email) {
    EranosMember_set_email_result const result = EranosMember_set_email(member, eranosDetailView(email));

    return eranosDetailErrorOf(result.is_ok, &result.err);
}

/// Clears the email address.
///
/// @param member The member
static inline void eranosMemberClearEmail(EranosMember *const member) { EranosMember_clear_email(member); }

/// The phone number, in E.164 form and in international form.
///
/// @param member The member
/// @return A copy of the value, which the caller destroys, or nullptr when it holds none
[[nodiscard]] static inline EranosPhoneNumber *eranosMemberPhone(EranosMember const *const member) {
    return EranosPhoneNumber_copy(EranosMember_phone(member));
}

/// Sets the phone number. The library parses the number, which it writes in E.164 form, and fills its international form.
///
/// @param member The member
/// @param phone The phone number, as UTF-8 ended by a NUL; nullptr reads as empty text
/// @return nullptr on success, or the error, which the caller destroys with eranosErrorDestroy: one of the kind ERANOS_ERROR_KIND_CONTACT for text
///   that is not a phone number, and of the kind ERANOS_ERROR_KIND_INVALID_TEXT for text that is not UTF-8
[[nodiscard]] static inline EranosError *eranosMemberSetPhone(EranosMember *const member, char const *const phone) {
    EranosMember_set_phone_result const result = EranosMember_set_phone(member, eranosDetailView(phone));

    return eranosDetailErrorOf(result.is_ok, &result.err);
}

/// Clears the phone number.
///
/// @param member The member
static inline void eranosMemberClearPhone(EranosMember *const member) { EranosMember_clear_phone(member); }

/// Where the member can be paid, in the order they were given.
///
/// @param member The member
/// @return A copy of the value, which the caller destroys
[[nodiscard]] static inline EranosPaymentAccountList *eranosMemberAccounts(EranosMember const *const member) {
    return EranosPaymentAccountList_copy(EranosMember_accounts(member));
}

/// Sets where the member can be paid, in the order they were given.
///
/// @param member The member
/// @param accounts Where the member can be paid, in the order they were given
static inline void eranosMemberSetAccounts(EranosMember *const member, EranosPaymentAccountList const *const accounts) {
    EranosMember_set_accounts(member, accounts);
}

/// Destroys @p member; destroying nullptr does nothing, as free() does.
///
/// @param member The member, which no call uses after this one, or nullptr
static inline void eranosMemberDestroy(EranosMember *const member) {
    if (nullptr != member) {
        EranosMember_destroy(member);
    }
}

/// A list of member records.
typedef struct EranosMemberList EranosMemberList;

/// How many records the list holds.
///
/// @param list The member list
/// @return The result
[[nodiscard]] static inline size_t eranosMemberListLength(EranosMemberList const *const list) { return EranosMemberList_len(list); }

/// Whether the list holds no record.
///
/// @param list The member list
/// @return Whether it holds none
[[nodiscard]] static inline bool eranosMemberListIsEmpty(EranosMemberList const *const list) { return EranosMemberList_is_empty(list); }

/// A copy of the record at `index`, absent past the end.
///
/// @param list The member list
/// @param index The index
/// @return A copy of the element at @p index, which the caller destroys, or nullptr past the end
[[nodiscard]] static inline EranosMember *eranosMemberListGet(EranosMemberList const *const list, size_t const index) {
    return EranosMember_copy(EranosMemberList_get(list, index));
}

/// Destroys @p list; destroying nullptr does nothing, as free() does.
///
/// @param list The member list, which no call uses after this one, or nullptr
static inline void eranosMemberListDestroy(EranosMemberList *const list) {
    if (nullptr != list) {
        EranosMemberList_destroy(list);
    }
}

#endif // ERANOS_MEMBERS_H
