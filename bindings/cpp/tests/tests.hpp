// Every test, under the file that defines it, where a comment says what breaks in an app if the test regresses.

#ifndef TESTS_HPP
#define TESTS_HPP

#include "support.hpp"

namespace eranos::tests {

// --- values.cpp ------------------------------------------------------------------------------------------------------

void aCurrencyHoldsWhatTheLibraryKnowsOfIt(Check &check) noexcept;
void everyCurrencyTheLibraryListsIsListedByCode(Check &check) noexcept;
void aCodeTheLibraryDoesNotListIsRefused(Check &check) noexcept;
void anErrorHoldsItsFailureAfterAMove(Check &check) noexcept;
void textThatIsNotUtf8IsRefusedBeforeTheLibrarySeesIt(Check &check) noexcept;
void anAmountParsesAndFormatsAsTheLibraryWritesIt(Check &check) noexcept;
void anAmountAndAFailureCarryTheirCurrency(Check &check) noexcept;
void anAmountFormatsWithItsCurrencysDecimalPlaces(Check &check) noexcept;
void amountsInOneCurrencyAddAndSubtract(Check &check) noexcept;
void amountsAddAndSubtractAsTheLibraryDoesUpToTheEndsOfTheRange(Check &check) noexcept;
void amountsConvertFromDoublesAsTheLibraryConvertsThem(Check &check) noexcept;
void aRateParsesAndConvertsAsTheLibraryDoes(Check &check) noexcept;
void percentagesAndPartsParseAndFormatAsTheLibraryDoes(Check &check) noexcept;
void ratesPercentagesAndPartsConvertFromDoublesAsTheLibraryConvertsThem(Check &check) noexcept;
void quantitiesParseConvertAndFormatAsTheLibraryDoes(Check &check) noexcept;
void datesAndTimesAreCheckedWhenMade(Check &check) noexcept;
void contactsAndAccountsAreCheckedAndMadeCanonical(Check &check) noexcept;
void everyIdentifierComparesAndHashesByItsText(Check &check) noexcept;
void everyIdentifierIsCheckedAndKeptAsItIsWritten(Check &check) noexcept;
void everyIdentifierTypeGeneratesANewIdentifierTheRulesAccept(Check &check) noexcept;

// --- records.cpp -----------------------------------------------------------------------------------------------------

void everyRecordAndAlternativeEqualsItsTwinAndDiffersFromAnother(Check &check) noexcept;

// --- entries.cpp -----------------------------------------------------------------------------------------------------

void anExpenseReadsBackAsItWasAdded(Check &check) noexcept;
void anExpenseWithoutACategoryOrATipReadsBackInTheBuiltInOneWithTheNoTipRule(Check &check) noexcept;
void aTransferAndAMemberReadBackAsTheyWereAdded(Check &check) noexcept;
void replacingAnEntryKeepsItsIdentifierAndReturnsItAsItWas(Check &check) noexcept;
void anEntryTheGroupDoesNotHoldIsNotReplaced(Check &check) noexcept;
void anEntryKeepsTheAppsIdentifierAndNoOtherEntryTakesIt(Check &check) noexcept;
void aMemberWhoseIdentifierIsNotTextRefusesTheSplitTheyAreIn(Check &check) noexcept;
void removingAnEntryReturnsItAndForgetsIt(Check &check) noexcept;
void aMemberInUseIsNotRemoved(Check &check) noexcept;
void anArchivedMemberJoinsNoNewExpense(Check &check) noexcept;
void theHelpersReadAnEntryAsTheLibraryDoes(Check &check) noexcept;
void anItemsLineTotalIsTheLibrarysProductRoundedHalfAwayFromZero(Check &check) noexcept;
void aDiscountComesOffEachUnitOrOffTheLineAsTheLibraryTakesIt(Check &check) noexcept;
void aDiscountTheLineCannotTakeIsRefusedByEveryTotal(Check &check) noexcept;
void aDiscountedLineReadsBackFromTheGroupAsItWasAdded(Check &check) noexcept;

// --- expense_group.cpp -----------------------------------------------------------------------------------------------

void aGroupHoldsItsDetailsAndChangesThem(Check &check) noexcept;
void theSummaryAndTheSharesAddUp(Check &check) noexcept;
void eachStrategySettlesEveryBalance(Check &check) noexcept;
void everyStrategyConvertsToTheGeneratedOneAndBack(Check &check) noexcept;
void aChangeOfCurrencyConvertsEveryEntry(Check &check) noexcept;
void aSavedGroupLoadsAsItWasSaved(Check &check) noexcept;
void anIdentifierThatIsNotOneIsRefusedByEveryLookup(Check &check) noexcept;
void aLookupOfAnIdentifierNothingHasFindsNone(Check &check) noexcept;
void everyErrorHoldsWhatItsFailureHolds(Check &check) noexcept;

// --- asynchronous.cpp ------------------------------------------------------------------------------------------------

void everyAsynchronousCallReturnsWhatItsSynchronousFormReturns(Check &check) noexcept;
void anAsynchronousCallReportsTheErrorItsSynchronousFormReturns(Check &check) noexcept;
void aReaderReadsTheGroupUntilItIsReleased(Check &check) noexcept;
void aWriterReadsAndChangesTheGroupUntilItIsReleased(Check &check) noexcept;
void aChangeWaitingBehindAReaderIsCancelledAndLeavesTheGroupAsItWas(Check &check) noexcept;
void everyKindOfAsynchronousCallReportsItsCancellation(Check &check) noexcept;

} // namespace eranos::tests

#endif // TESTS_HPP
