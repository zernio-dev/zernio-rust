# ListTrackingSiteAdAccounts200ResponseAdAccountsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**account_id** | **String** | The connected account (connection) id. | 
**platform** | **String** | Such as `metaads`, `googleads` or `tiktokads`. | 
**ad_account_id** | Option<**String**> | The ad account on the platform. Null for a connection with no ad account level. | 
**name** | Option<**String**> |  | 
**destinations** | [**Vec<models::ListTrackingSiteAdAccounts200ResponseAdAccountsInnerDestinationsInner>**](ListTrackingSiteAdAccounts200ResponseAdAccountsInnerDestinationsInner.md) |  | 
**can_create** | **bool** | Whether Zernio can create a purchase destination on this account (`newDestination` on link). | 
**picked** | **bool** | The ad account chosen for its connection, or the connection's only one. | 
**error** | Option<**String**> | Why its destinations could not be read. Reconnect the account, then retry. | [optional]
**delivery_problem** | Option<**String**> | Why the profile's own events (website, stores, CRM) cannot reach this connection: it was connected by someone outside the profile's team. Its rules that take those events fail, and new ones are refused, until it is reconnected from an account in the team. | [optional]
**rules** | [**Vec<models::ListTrackingSiteAdAccounts200ResponseAdAccountsInnerRulesInner>**](ListTrackingSiteAdAccounts200ResponseAdAccountsInnerRulesInner.md) | The forwarding rules sending this account conversions, one per destination linked. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


