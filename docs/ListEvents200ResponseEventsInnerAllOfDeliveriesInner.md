# ListEvents200ResponseEventsInnerAllOfDeliveriesInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**platform** | Option<**String**> | Ad platform of the destination, such as `metaads`; empty when the send failed before the platform was known. | [optional]
**status** | Option<**Status**> | `dropped`: not sent, the visitor did not consent. (enum: sent, retrying, failed, dropped) | [optional]
**event_name_sent** | Option<**String**> | The event name this destination got when its forwarding rule's `eventNameMap` renamed the event. Null when it got the name the event arrived with, and on sends logged before Zernio recorded it. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


