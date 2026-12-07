# SendEvents200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**events_received** | Option<**i32**> | Events in the request. | [optional]
**stored** | Option<**bool**> | Whether the events were stored for reporting (always false with testCode). | [optional]
**test_code** | Option<**String**> | The test code forwarded to every destination, or `null` when the request carried none. | [optional]
**warnings** | Option<[**Vec<models::EventSendWarning>**](EventSendWarning.md)> | Left out when there is nothing to warn about.  - `no_destination`: no forwarding rule took the events, so they were stored but sent to no platform. - `consent_missing`: events whose visitor is in the EEA, UK or Switzerland were not sent to some platforms because the request does not grant consent. Send `consent.adUserData` \"GRANTED\" (`consent.analyticsStorage` for Google Analytics), on the request or on each event, when the visitor agreed. | [optional]
**destinations** | Option<[**Vec<models::SendEvents200ResponseDestinationsInner>**](SendEvents200ResponseDestinationsInner.md)> |  | [optional]
**queued_destinations** | Option<**i32**> | Destinations whose sends were queued (all of them with `mode: async`, retries with `sync`). | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


