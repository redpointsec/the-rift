import { gql } from "@apollo/client";

export const ME = gql`
  query Me {
    me {
      id
      username
      email
      profilePicture
      bio
      isPrivate
    }
  }
`;

export const GET_USER = gql`
  query GetUser($username: String!) {
    getUser(username: $username) {
      id
      username
      bio
      profilePicture
      isPrivate
    }
  }
`;

export const SEARCH_USERS = gql`
  query SearchUsers($query: String!) {
    searchUsers(query: $query) {
      id
      username
      profilePicture
    }
  }
`;

export const GET_FRIENDS = gql`
  query GetFriends($userId: ID!) {
    getFriends(userId: $userId) {
      id
      username
      profilePicture
    }
  }
`;

export const GET_FRIEND_STATUS = gql`
  query GetFriendStatus($userId: ID!) {
    getFriendStatus(userId: $userId)
  }
`;

export const GET_USER_POSTS = gql`
  query GetUserPosts($userId: ID!) {
    getUserPosts(userId: $userId) {
      id
      authorId
      authorUsername
      authorPicture
      content
      imageUrl
      createdAt
      likeCount
      likedByMe
      commentCount
    }
  }
`;

export const GET_FEED = gql`
  query GetFeed {
    getFeed {
      id
      authorId
      authorUsername
      authorPicture
      content
      imageUrl
      createdAt
      likeCount
      likedByMe
      commentCount
    }
  }
`;

export const GET_POST = gql`
  query GetPost($id: ID!) {
    getPost(id: $id) {
      id
      authorId
      authorUsername
      authorPicture
      content
      imageUrl
      createdAt
      likeCount
      likedByMe
      commentCount
    }
  }
`;

export const GET_UNREAD_NOTIFICATION_COUNT = gql`
  query GetUnreadNotificationCount {
    getUnreadNotificationCount
  }
`;

export const GET_NOTIFICATIONS = gql`
  query GetNotifications {
    getNotifications {
      id
      notificationType
      actorId
      actorUsername
      actorPicture
      targetId
      read
      createdAt
    }
  }
`;

export const GET_COMMENTS = gql`
  query GetComments($postId: ID!) {
    getComments(postId: $postId) {
      id
      postId
      authorId
      authorUsername
      authorPicture
      content
      likeCount
      likedByMe
      createdAt
    }
  }
`;

export const GET_CONVERSATIONS = gql`
  query GetConversations {
    getConversations {
      id
      otherUserId
      otherUsername
      otherPicture
      status
      isRequester
      lastMessage
      updatedAt
    }
  }
`;

export const GET_MESSAGES = gql`
  query GetMessages($conversationId: ID!) {
    getMessages(conversationId: $conversationId) {
      id
      conversationId
      senderId
      senderUsername
      senderPicture
      content
      createdAt
    }
  }
`;
