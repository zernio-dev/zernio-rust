# SendEventsRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**profile_id** | **String** | Profile the events belong to. Its saved destinations receive the events. | 
**events** | [**Vec<models::ConversionEvent>**](ConversionEvent.md) |  | 
**destinations** | Option<[**Vec<models::SendEventsRequestDestinationsInner>**](SendEventsRequestDestinationsInner.md)> | Send to these destinations instead of the saved ones (every event goes to each).  A Google Analytics stream is sent to with the Measurement Protocol API secret saved on a forwarding rule for the same account and stream: the rule of this `profileId`, else the most recently changed one in your other profiles. With none saved, the destination's `error` says how to save one.  | [optional]
**consent** | Option<[**models::EventConsent**](EventConsent.md)> | Every event's consent, unless the event sets its own (see Consent above). | [optional]
**test_code** | Option<**String**> | Forwarded as each platform test code (see POST /v1/ads/conversions). A root-level `test_event_code` is accepted as an alias. Test events are not stored. A destination whose platform has no test mode is sent nothing: its events are in `skipped` with code `TEST_MODE_UNSUPPORTED`, not in `failures`. | [optional]
**mode** | Option<**Mode**> | `sync` sends to every destination before answering (200, per-destination results). `async` stores and queues the sends, then answers 202 at once; each send is retried while the platform fails for now, and its outcome shows on GET /v1/events/{eventId}. Requests with `testCode` always send now. (enum: sync, async) | [optional][default to Sync]
**source** | Option<**Source**> | The integration sending the request, when it is one Zernio counts: `sgtm` for the Zernio Conversions tag in a server-side Google Tag Manager container. The events are stored with source `api` as any other request. (enum: sgtm) | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


