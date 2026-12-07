# ListEvents200ResponseEventsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**event_id** | Option<**String**> |  | [optional]
**profile_id** | Option<**String**> | The profile the event was stored under. | [optional]
**source** | Option<**String**> | Where the event came from: `api`, `relay`, `web`, `shopify`, `woocommerce`, `stripe`, `paddle`, `whop`, `chargebee`, `hubspot`, `salesforce`, `gohighlevel`, `meta_leads`, `google_leads`, `linkedin_leads`, `tiktok_leads`, `form_leads` (a website form or `POST /v1/leads`) or `postback` (an affiliate network's postback to a tracking link). | [optional]
**event_name** | Option<**String**> |  | [optional]
**event_time** | Option<**String**> |  | [optional]
**received_at** | Option<**String**> |  | [optional]
**action_source** | Option<**String**> |  | [optional]
**value** | Option<**f64**> |  | [optional]
**currency** | Option<**String**> |  | [optional]
**source_url** | Option<**String**> | Origin, path and attribution parameters only. | [optional]
**utm** | Option<[**models::StoredEventUtm**](StoredEventUtm.md)> |  | [optional]
**zrn** | Option<**String**> | Ad ID from the `zrn` parameter Zernio adds to links of ads it creates. | [optional]
**click_ids** | Option<[**models::StoredEventClickIds**](StoredEventClickIds.md)> |  | [optional]
**destinations_sent** | Option<**i32**> | Destinations the event was forwarded to. | [optional]
**has_email** | Option<**bool**> |  | [optional]
**has_phone** | Option<**bool**> |  | [optional]
**has_external_id** | Option<**bool**> |  | [optional]
**paired_event_id** | Option<**String**> | In a `GET /v1/events` page: the other copy of the same conversion, when a website tag (`web`) and a server send both stored it under different event ids (same event name, a shared identifier, at most 30 minutes apart). `null` otherwise, and always `null` from `GET /v1/events/{eventId}`. | [optional]
**ad** | Option<[**models::StoredEventAd**](StoredEventAd.md)> |  | [optional]
**campaign** | Option<[**models::StoredEventCampaign**](StoredEventCampaign.md)> |  | [optional]
**counted** | Option<**bool**> | `false` for a website (`web`) copy of an event name a server source also reported that day: the server copy counts in the overview and campaign results, and this one is kept but not counted. | [optional]
**deliveries** | Option<[**Vec<models::ListEvents200ResponseEventsInnerAllOfDeliveriesInner>**](ListEvents200ResponseEventsInnerAllOfDeliveriesInner.md)> | Each destination the event was forwarded to, with its latest send status. The full detail is on GET /v1/events/{eventId}. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


