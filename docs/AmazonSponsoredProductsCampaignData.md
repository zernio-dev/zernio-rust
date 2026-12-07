# AmazonSponsoredProductsCampaignData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ad_product** | **AdProduct** |  (enum: SPONSORED_PRODUCTS) | 
**targeting_type** | Option<**TargetingType**> | Required for a new campaign. MANUAL targets keywords and productTargets; AUTO lets Amazon match searches and products (tune them with autoTargeting). Immutable. (enum: MANUAL, AUTO) | [optional]
**bidding_strategy** | Option<**BiddingStrategy**> | Dynamic bidding: LEGACY_FOR_SALES lowers bids when a sale is unlikely, AUTO_FOR_SALES raises and lowers them (up to +100%), MANUAL keeps them fixed. (enum: LEGACY_FOR_SALES, AUTO_FOR_SALES, MANUAL) | [optional][default to LegacyForSales]
**placement_bidding** | Option<[**Vec<models::AmazonSponsoredProductsCampaignDataPlacementBiddingInner>**](AmazonSponsoredProductsCampaignDataPlacementBiddingInner.md)> | Bid increase per placement, added on top of the bid (50 on a 1.00 bid gives 1.50 at the top of search). | [optional]
**portfolio_id** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


