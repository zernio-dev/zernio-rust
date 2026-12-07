# GetEventsOverviewDaily200ResponseDuplicatesRemoved

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**repeats_not_sent** | Option<**i32**> | Repeats of an event a destination had already accepted, which Zernio did not send again (once per event and destination). | [optional]
**pixel_copies_merged** | Option<**i32**> | Website conversions Zernio sent to a platform whose browser pixel also fired with the same event id, so the platform kept one (once per event and platform). | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


