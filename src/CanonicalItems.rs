//! Explicit canonical typed item alternatives; existing Value-returning methods remain available.
use crate::BetaPublic1Types::PublicBetaAgentSessionItem;
use crate::BetaPublic2Types::PublicBetaBetaResponseItem;
use crate::CommonPublicTypes::PublicConversationsConversationItem;
use crate::ResponsePublic2Types::PublicResponsesResponseItem;
use crate::{Error, IndexedPage, IndexedRequest};
pub type AgentSessionItemPage = IndexedPage<PublicBetaAgentSessionItem, false>;
pub type AgentSessionOpaqueItemPage = IndexedPage<PublicBetaAgentSessionItem, true>;
pub type BetaResponseItemPage = IndexedPage<PublicBetaBetaResponseItem, false>;
pub type ResponseItemPage = IndexedPage<PublicResponsesResponseItem, false>;
pub type ConversationItemPage = IndexedPage<PublicConversationsConversationItem, true>;
pub type ConversationItem = PublicConversationsConversationItem;
impl<'a> crate::ExtraResources::GenBetaAgentsSessionsItemsResource<'a> {
    pub fn PrepareListCanonical(
        &self,
        sessionId: &str,
        params: &crate::ExtraResources::GenBetaAgentsSessionsItemsListRequest,
    ) -> Result<IndexedRequest<AgentSessionItemPage>, Error> {
        Ok(self
            .PrepareList(sessionId, params)?
            .DecodeAs::<AgentSessionItemPage>())
    }
    pub async fn ListCanonical(
        &self,
        sessionId: &str,
        params: &crate::ExtraResources::GenBetaAgentsSessionsItemsListRequest,
    ) -> Result<AgentSessionItemPage, Error> {
        self.PrepareListCanonical(sessionId, params)?
            .Send(self.client)
            .await
    }
}
impl<'a> crate::ExtraResources::GenBetaAgentsSessionsSubagentsItemsResource<'a> {
    pub fn PrepareListCanonical(
        &self,
        sessionId: &str,
        subagentId: &str,
        params: &crate::ExtraResources::GenBetaAgentsSessionsSubagentsItemsListRequest,
    ) -> Result<IndexedRequest<AgentSessionItemPage>, Error> {
        Ok(self
            .PrepareList(sessionId, subagentId, params)?
            .DecodeAs::<AgentSessionItemPage>())
    }
    pub async fn ListCanonical(
        &self,
        sessionId: &str,
        subagentId: &str,
        params: &crate::ExtraResources::GenBetaAgentsSessionsSubagentsItemsListRequest,
    ) -> Result<AgentSessionItemPage, Error> {
        self.PrepareListCanonical(sessionId, subagentId, params)?
            .Send(self.client)
            .await
    }
}
impl<'a> crate::ExtraResources::GenBetaAgentsSessionsSubagentsTurnsItemsResource<'a> {
    pub fn PrepareListCanonical(
        &self,
        sessionId: &str,
        subagentId: &str,
        turnId: &str,
        params: &crate::ExtraResources::GenBetaAgentsSessionsSubagentsTurnsItemsListRequest,
    ) -> Result<IndexedRequest<AgentSessionItemPage>, Error> {
        Ok(self
            .PrepareList(sessionId, subagentId, turnId, params)?
            .DecodeAs::<AgentSessionItemPage>())
    }
    pub async fn ListCanonical(
        &self,
        sessionId: &str,
        subagentId: &str,
        turnId: &str,
        params: &crate::ExtraResources::GenBetaAgentsSessionsSubagentsTurnsItemsListRequest,
    ) -> Result<AgentSessionItemPage, Error> {
        self.PrepareListCanonical(sessionId, subagentId, turnId, params)?
            .Send(self.client)
            .await
    }
}
impl<'a> crate::ExtraResources::GenBetaAgentsSessionsTurnsItemsResource<'a> {
    pub fn PrepareListCanonical(
        &self,
        sessionId: &str,
        turnId: &str,
        params: &crate::ExtraResources::GenBetaAgentsSessionsTurnsItemsListRequest,
    ) -> Result<IndexedRequest<AgentSessionOpaqueItemPage>, Error> {
        Ok(self
            .PrepareList(sessionId, turnId, params)?
            .DecodeAs::<AgentSessionOpaqueItemPage>())
    }
    pub async fn ListCanonical(
        &self,
        sessionId: &str,
        turnId: &str,
        params: &crate::ExtraResources::GenBetaAgentsSessionsTurnsItemsListRequest,
    ) -> Result<AgentSessionOpaqueItemPage, Error> {
        self.PrepareListCanonical(sessionId, turnId, params)?
            .Send(self.client)
            .await
    }
}
impl<'a> crate::IndexedResources::GenBetaResponsesInputItemsResource<'a> {
    pub fn PrepareListCanonical(
        &self,
        responseId: &str,
        params: &crate::IndexedResources::GenBetaResponsesInputItemsListRequest,
    ) -> Result<IndexedRequest<BetaResponseItemPage>, Error> {
        Ok(self
            .PrepareList(responseId, params)?
            .DecodeAs::<BetaResponseItemPage>())
    }
    pub async fn ListCanonical(
        &self,
        responseId: &str,
        params: &crate::IndexedResources::GenBetaResponsesInputItemsListRequest,
    ) -> Result<BetaResponseItemPage, Error> {
        self.PrepareListCanonical(responseId, params)?
            .Send(self.client)
            .await
    }
}
impl<'a> crate::IndexedResources::GenConversationsItemsResource<'a> {
    pub fn PrepareListCanonical(
        &self,
        conversationId: &str,
        params: &crate::IndexedResources::GenConversationsItemsListRequest,
    ) -> Result<IndexedRequest<ConversationItemPage>, Error> {
        Ok(self
            .PrepareList(conversationId, params)?
            .DecodeAs::<ConversationItemPage>())
    }
    pub async fn ListCanonical(
        &self,
        conversationId: &str,
        params: &crate::IndexedResources::GenConversationsItemsListRequest,
    ) -> Result<ConversationItemPage, Error> {
        self.PrepareListCanonical(conversationId, params)?
            .Send(self.client)
            .await
    }
}
impl<'a> crate::IndexedResources::GenConversationsItemsResource<'a> {
    pub fn PrepareRetrieveCanonical(
        &self,
        conversationId: &str,
        itemId: &str,
        params: &crate::IndexedResources::GenConversationsItemsRetrieveRequest,
    ) -> Result<IndexedRequest<ConversationItem>, Error> {
        Ok(self
            .PrepareRetrieve(conversationId, itemId, params)?
            .DecodeAs::<ConversationItem>())
    }
    pub async fn RetrieveCanonical(
        &self,
        conversationId: &str,
        itemId: &str,
        params: &crate::IndexedResources::GenConversationsItemsRetrieveRequest,
    ) -> Result<ConversationItem, Error> {
        self.PrepareRetrieveCanonical(conversationId, itemId, params)?
            .Send(self.client)
            .await
    }
}
impl<'a> crate::StrictStableResources::GenResponsesInputItemsResource<'a> {
    pub fn PrepareListCanonical(
        &self,
        responseId: &str,
        params: &crate::StrictStableResources::GenResponsesInputItemsListRequest,
    ) -> Result<IndexedRequest<ResponseItemPage>, Error> {
        Ok(self
            .PrepareList(responseId, params)?
            .DecodeAs::<ResponseItemPage>())
    }
    pub async fn ListCanonical(
        &self,
        responseId: &str,
        params: &crate::StrictStableResources::GenResponsesInputItemsListRequest,
    ) -> Result<ResponseItemPage, Error> {
        self.PrepareListCanonical(responseId, params)?
            .Send(self.client)
            .await
    }
}
