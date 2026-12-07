# SendEvents200ResponseDestinationsInnerSkippedInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**event_index** | Option<**i32**> | Position of the event in the request's `events` array, counted from 0. | [optional]
**event_id** | Option<**String**> |  | [optional]
**code** | Option<**String**> | Set when the skip has a reason of its own: `TEST_MODE_UNSUPPORTED` means the request carried `testCode` and the platform has no test mode, so Zernio sent nothing rather than record a real conversion. Absent for a repeat. | [optional]
**message** | Option<**String**> | The reason in words, set with `code`. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


