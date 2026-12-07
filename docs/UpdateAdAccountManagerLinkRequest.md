# UpdateAdAccountManagerLinkRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. Cannot be combined with `validateOnly`. | [optional]
**account_id** | **String** | Google ads SocialAccount id. | 
**manager_customer_id** | **String** | Manager customer id, digits only. | 
**client_customer_id** | **String** | Client customer id, digits only. | 
**manager_link_id** | **String** | Numeric link id from GET /v1/ads/accounts/hierarchy. | 
**action** | **Action** |  (enum: accept, decline, cancel, unlink) | 
**validate_only** | Option<**bool**> |  | [optional][default to false]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


