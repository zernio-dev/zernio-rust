# ConnectCustomDomain

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**hostname** | **String** | The subdomain, such as `connect.yourbrand.com`. | 
**zone** | **String** | The registered domain the records live in, such as `yourbrand.com`. | 
**status** | **Status** | `pending` until the TXT record is found and the certificate is issued, `active` once the domain serves the connect screens, `failed` when it stopped pointing at Zernio (remove it and add it again). (enum: pending, active, failed) | 
**connect_enabled** | **bool** | Whether new connect links open on this domain while it is active. | 
**ownership_verified** | **bool** | True once the TXT record was found. | 
**records** | [**Vec<models::ConnectCustomDomainRecordsInner>**](ConnectCustomDomainRecordsInner.md) | The DNS records to add at your DNS provider. | 
**activated_at** | Option<**String**> |  | 
**created_at** | **String** |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


