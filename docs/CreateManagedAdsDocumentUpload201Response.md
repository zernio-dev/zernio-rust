# CreateManagedAdsDocumentUpload201Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**upload_url** | **String** | PUT the file here with the `Content-Type` header set to `contentType`. | 
**document_key** | **String** | Send this to `POST` or `PATCH /v1/ads/managed/enrollment` once uploaded. | 
**content_type** | **String** |  | 
**max_bytes** | **i32** | The largest file accepted, in bytes (10 MB). | 
**expires_in** | **i32** | Seconds the link stays valid. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


