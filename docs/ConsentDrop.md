# ConsentDrop

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**event_index** | Option<**i32**> | Position of the event in the request's `events` array, counted from 0, also when repeats or events this destination does not take were left out. | [optional]
**event_id** | Option<**String**> |  | [optional]
**reason** | Option<**Reason**> | - `consent_denied`: a signal the platform needs is `DENIED`. - `consent_missing`: the visitor is in the EEA, UK or CH and the signal was never given. - `click_expired` (Google): the ad click is older than the conversion action's click-through window. - `braid_one_per_click` (Google): a gbraid or wbraid was the only click id, and the action counts one conversion per click, which takes neither.  (enum: consent_denied, consent_missing, click_expired, braid_one_per_click) | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


