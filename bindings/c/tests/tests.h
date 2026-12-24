// Every test, under the file that defines it, where a comment says what breaks in an app if the test regresses.

#ifndef TESTS_H
#define TESTS_H

#include "support.h"

// --- values.c --------------------------------------------------------------------------------------------------------

void aTextHoldsWhatTheLastCallWrote(Check *check);
void aCurrencyHoldsWhatTheLibraryKnowsOfIt(Check *check);
void textThatIsNotUtf8IsRefusedAndNullReadsAsEmpty(Check *check);
void anAmountParsesFormatsAndAdds(Check *check);
void anAmountAndAFailureCarryTheirCurrency(Check *check);
void anAmountFormatsWithItsCurrencysDecimalPlaces(Check *check);
void amountsConvertFromDoublesAsTheLibraryConvertsThem(Check *check);
void ratesPercentagesAndPartsParseFormatAndCheckAsTheLibraryDoes(Check *check);
void ratesPercentagesAndPartsConvertFromDoublesAsTheLibraryConvertsThem(Check *check);
void quantitiesParseConvertFormatAndCheckAsTheLibraryDoes(Check *check);
void anItemsLineTotalIsTheLibrarysProductRoundedHalfAwayFromZero(Check *check);
void aDiscountReadsBackAsItWasMadeAndStartsOffTheLine(Check *check);
void aDiscountComesOffEachUnitOrOffTheLineAsTheLibraryTakesIt(Check *check);
void aDiscountTheLineCannotTakeIsRefusedByEveryTotal(Check *check);
void aDiscountedLineReadsBackFromTheGroupAsItWasAdded(Check *check);
void datesAndTimesAreCheckedAndWritten(Check *check);
void contactsAndAccountsAreCheckedAndMadeCanonical(Check *check);
void anIdentifierIsCheckedAndKeptAsItIsWritten(Check *check);
void aGeneratedIdentifierIsNewAndOneTheRulesAccept(Check *check);
void aListOfIdentifiersKeepsItsOrder(Check *check);
void aValueThatIsNoEnumeratorEndsTheProgram(Check *check);

// --- entries.c -------------------------------------------------------------------------------------------------------

void everyShareOfASplitReadsBackAsItWasMade(Check *check);
void itemsTipsAndCostsReadBackAsTheyWereMade(Check *check);
void anExpenseReadsBackEveryFieldItWasGiven(Check *check);
void aTransferReadsBackEveryFieldItWasGiven(Check *check);
void aMemberAndTheirAccountsReadBackAsTheyWereGiven(Check *check);
void aCategoryReadsBackAsItWasGiven(Check *check);
void everyBalanceFormatsAsTheLibraryWritesIt(Check *check);
void destroyingNullDoesNothing(Check *check);

// --- expense_group.c -------------------------------------------------------------------------------------------------

void aGroupHoldsItsDetailsAndChangesThem(Check *check);
void entriesComeAndGoThroughTheGroup(Check *check);
void anExpenseWithoutACategoryOrATipReadsBackInTheBuiltInOneWithTheNoTipRule(Check *check);
void anEntryKeepsTheAppsIdentifierAndNoOtherEntryTakesIt(Check *check);
void aPhoneNumberAndAnIbanComeBackFromTheGroupWithTheTextTheLibraryDerives(Check *check);
void anIdentifierThatIsNotOneIsRefusedByEveryLookup(Check *check);
void everyCallOfTheGroupRefusesTextThatIsNotUtf8(Check *check);
void aLookupOfAnIdentifierNothingHasReportsNoErrorAndNoObject(Check *check);
void theParticipantsOfASplitAndOfAnExpenseAreTheirMembers(Check *check);
void anEntryTheGroupDoesNotHoldIsNeitherReplacedNorRemoved(Check *check);
void theSummaryAndTheSharesAddUp(Check *check);
void eachStrategySettlesEveryBalance(Check *check);
void anExactPlanTooLargeToComputeIsRefused(Check *check);
void aChangeOfCurrencyConvertsEveryEntry(Check *check);
void aSavedGroupLoadsAsItWasSaved(Check *check);
void everyErrorHoldsWhatItsFailureHolds(Check *check);

// --- asynchronous.c --------------------------------------------------------------------------------------------------

void everyAsynchronousCallReportsWhatItsSynchronousFormReturns(Check *check);
void everyAsynchronousCallRefusesTextThatIsNotUtf8(Check *check);
void aReaderReadsTheGroupUntilItIsReleased(Check *check);
void everyReadOfAReleasedReaderFails(Check *check);
void everyLookupOfAReaderRefusesTextThatIsNotUtf8(Check *check);
void aWriterReadsAndChangesTheGroupUntilItIsReleased(Check *check);
void everyCallOfAReleasedWriterFails(Check *check);
void everyCallOfAWriterRefusesTextThatIsNotUtf8(Check *check);
void aChangeWaitingBehindAReaderIsCancelledAndLeavesTheGroupAsItWas(Check *check);

#endif // TESTS_H
