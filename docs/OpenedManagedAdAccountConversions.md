# OpenedManagedAdAccountConversions

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**state** | Option<**State**> |  (enum: connected, needs_tag, not_connected) | [optional]
**automatic** | Option<**bool**> |  | [optional]
**destinations** | Option<[**Vec<models::OpenedManagedAdAccountConversionsDestinationsInner>**](OpenedManagedAdAccountConversionsDestinationsInner.md)> |  | [optional]
**missed_events** | Option<[**Vec<models::OpenedManagedAdAccountConversionsMissedEventsInner>**](OpenedManagedAdAccountConversionsMissedEventsInner.md)> | With `connected`: events the network refused while the others connected. Set them up from Conversions. | [optional]
**reason** | Option<**String**> | With `not_connected`: why. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


