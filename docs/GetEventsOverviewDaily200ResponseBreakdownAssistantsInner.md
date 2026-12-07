# GetEventsOverviewDaily200ResponseBreakdownAssistantsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**assistant** | Option<**String**> | chatgpt, claude, perplexity, gemini, copilot, meta_ai, grok, deepseek, mistral, you, phind or poe; `unknown` for an assistant touch that named none. | [optional]
**conversions** | Option<**i32**> | The conversions it touched. | [optional]
**credit** | Option<[**std::collections::HashMap<String, models::GetEventsOverviewDaily200ResponseBreakdownAssistantsInnerCreditValue>**](GetEventsOverviewDaily200ResponseBreakdownAssistantsInnerCreditValue.md)> | Per credit model (first_touch, last_non_direct, linear, position_based, time_decay, w_shaped), its share of the conversions (summed, so fractional) and of their value in the currency of `totals`. A model where it got no share is absent. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


