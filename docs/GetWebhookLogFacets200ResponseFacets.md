# GetWebhookLogFacets200ResponseFacets

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**status** | **std::collections::HashMap<String, i32>** | Deliveries per outcome (`success`, `failed`). An outcome with no deliveries is absent. | 
**event** | **std::collections::HashMap<String, i32>** | Deliveries per event type (e.g. `post.published`). An event with no deliveries is absent. | 
**latency_avg_ms** | **i32** | Average response time of your endpoints in milliseconds, over deliveries with a recorded response time. 0 when there are none. | 
**latency_p95_ms** | **i32** | 95th-percentile response time in milliseconds. 0 when there are none. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


