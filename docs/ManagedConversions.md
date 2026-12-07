# ManagedConversions

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**state** | **State** |  (enum: connected, needs_tag, not_connected) | 
**automatic** | Option<**bool**> | With `connected`: true only in the answer of the call that just connected it (when the account opened, or `POST .../conversions`). Later reads, `GET /v1/ads/budget` included, give false. | [optional]
**destinations** | Option<[**Vec<models::ManagedConversionsDestinationsInner>**](ManagedConversionsDestinationsInner.md)> | With `connected`: the conversion destinations sending to the account. | [optional]
**missed_events** | Option<[**Vec<models::ManagedConversionsMissedEventsInner>**](ManagedConversionsMissedEventsInner.md)> | With `connected`, only right after connecting: events the network refused while the others connected. Set them up from Conversions. | [optional]
**reason** | Option<**String**> | With `not_connected`: why. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


