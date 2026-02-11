## Methods

### Authorization

| Method                         | Implemented? |
| ------------------------------ | ------------ |
| token (password authorization) | ✅           |
| authorize (OAuth)              | ❌           |

### Account

| Method                  | Implemented? |
| ----------------------- | ------------ |
| account.getProfileInfo  | ❌           |
| account.getInfo         | ❌           |
| account.setOnline       | ❌           |
| account.getCounters     | ❌           |
| account.saveProfileInfo | ❌           |
| account.getBalance      | ❌           |
| account.getOvkSettings  | ❌           |
| account.sendVotes       | ❌           |
| account.ban             | ❌           |
| account.unban           | ❌           |

### Audio

| Method                 | Implemented? |
| ---------------------- | ------------ |
| audio.getById          | ❌           |
| audio.isLagtrain       | ❌           |
| audio.getPopular       | ❌           |
| audio.search           | ❌           |
| audio.getCount         | ❌           |
| audio.get              | ❌           |
| audio.getLyrics        | ❌           |
| audio.beacon           | ❌           |
| audio.setBroadcast     | ❌           |
| audio.getBroadcastList | ❌           |
| audio.edit             | ❌           |
| audio.add              | ❌           |
| audio.delete           | ❌           |
| audio.getAlbums        | ❌           |
| audio.searchAlbums     | ❌           |
| audio.addAlbum         | ❌           |
| audio.editAlbum        | ❌           |
| audio.deleteAlbum      | ❌           |
| audio.moveToAlbum      | ❌           |
| audio.removeFromAlbum  | ❌           |
| audio.bookmarkAlbum    | ❌           |
| audio.unbookmarkAlbum  | ❌           |

### Board

| Method              | Implemented? |
| ------------------- | ------------ |
| board.addTopic      | ❌           |
| board.closeTopic    | ❌           |
| board.createComment | ❌           |
| board.deleteComment | ❌           |
| board.deleteTopic   | ❌           |
| board.editTopic     | ❌           |
| board.fixTopic      | ❌           |
| board.getComments   | ❌           |
| board.getTopics     | ❌           |
| board.openTopic     | ❌           |
| board.unfixTopic    | ❌           |

### Docs

| Method        | Implemented? |
| ------------- | ------------ |
| docs.add      | ❌           |
| docs.delete   | ❌           |
| docs.edit     | ❌           |
| docs.get      | ❌           |
| docs.getById  | ❌           |
| docs.getTypes | ❌           |
| docs.getTags  | ❌           |
| docs.search   | ❌           |

### Friends

| Method              | Implemented? |
| ------------------- | ------------ |
| friends.add         | ❌           |
| friends.areFriends  | ❌           |
| friends.delete      | ❌           |
| friends.get         | ❌           |
| friends.getRequests | ❌           |

### Gifts

| Method                   | Implemented? |
| ------------------------ | ------------ |
| gifts.get                | ❌           |
| gifts.getCategories      | ❌           |
| gifts.getGiftsInCategory | ❌           |
| gifts.send               | ❌           |

### Groups

| Method             | Implemented? |
| ------------------ | ------------ |
| groups.create      | ❌           |
| groups.edit        | ❌           |
| groups.get         | ❌           |
| groups.getById     | ❌           |
| groups.getMembers  | ❌           |
| groups.getSettings | ❌           |
| groups.isMember    | ❌           |
| groups.join        | ❌           |
| groups.leave       | ❌           |
| groups.search      | ❌           |

### Likes

| Method        | Implemented? |
| ------------- | ------------ |
| likes.add     | ❌           |
| likes.delete  | ❌           |
| likes.getList | ❌           |
| likes.isLiked | ❌           |

### Messages

| Method                        | Implemented? |
| ----------------------------- | ------------ |
| messages.delete               | ❌           |
| messages.edit                 | ❌           |
| messages.getById              | ❌           |
| messages.getConversations     | ❌           |
| messages.getConversationsById | ❌           |
| messages.getHistory           | ❌           |
| messages.getLongPollHistory   | ❌           |
| messages.getLongPollServer    | ❌           |
| messages.restore              | ❌           |
| messages.send                 | ❌           |

### Newsfeed

| Method             | Implemented? |
| ------------------ | ------------ |
| newsfeed.addBan    | ❌           |
| newsfeed.deleteBan | ❌           |
| newsfeed.get       | ✅           |
| newsfeed.getBanned | ❌           |
| newsfeed.getGlobal | ✅           |

### Notes

| Method              | Implemented? |
| ------------------- | ------------ |
| notes.add           | ❌           |
| notes.createComment | ❌           |
| notes.delete        | ❌           |
| notes.edit          | ❌           |
| notes.get           | ❌           |
| notes.getById       | ❌           |
| notes.getComments   | ❌           |

### Notifications

| Method                     | Implemented? |
| -------------------------- | ------------ |
| notifications.get          | ❌           |
| notifications.markAsViewed | ❌           |

### Ovk

| Method            | Implemented? |
| ----------------- | ------------ |
| ovk.aboutInstance | ✅           |
| ovk.chickenWings  | ✅           |
| ovk.test          | ✅           |
| ovk.version       | ✅           |

### Pay

| Method                 | Implemented? |
| ---------------------- | ------------ |
| pay.getIdByMarketingId | ❌           |
| pay.verifyOrder        | ❌           |

### Photos

| Method                           | Implemented? |
| -------------------------------- | ------------ |
| photos.createAlbum               | ❌           |
| photos.delete                    | ❌           |
| photos.deleteAlbum               | ❌           |
| photos.edit                      | ❌           |
| photos.editAlbum                 | ❌           |
| photos.get                       | ❌           |
| photos.getAlbums                 | ❌           |
| photos.getAlbumsCount            | ❌           |
| photos.getAll                    | ❌           |
| photos.getById                   | ❌           |
| photos.getComments               | ❌           |
| photos.getOwnerPhotoUploadServer | ❌           |
| photos.getWallUploadServer       | ❌           |
| photos.save                      | ❌           |
| photos.saveOwnerPhoto            | ❌           |
| photos.saveWallPhoto             | ❌           |

### Polls

| Method           | Implemented? |
| ---------------- | ------------ |
| polls.addVote    | ❌           |
| polls.create     | ❌           |
| polls.deleteVote | ❌           |
| polls.getById    | ❌           |
| polls.getVoters  | ❌           |

### Reports

| Method      | Implemented? |
| ----------- | ------------ |
| reports.add | ❌           |

### Status

| Method     | Implemented? |
| ---------- | ------------ |
| status.get | ❌           |
| status.set | ❌           |

### Users

| Method             | Implemented? |
| ------------------ | ------------ |
| users.get          | ✅           |
| users.getFollowers | ✅           |
| users.search       | ✅           |

### Utils

| Method                  | Implemented? |
| ----------------------- | ------------ |
| utils.getServerTime     | ❌           |
| utils.resolveScreenName | ❌           |

### Video

| Method       | Implemented? |
| ------------ | ------------ |
| video.get    | ❌           |
| video.search | ❌           |

### Wall

| Method                  | Implemented? |
| ----------------------- | ------------ |
| wall.checkCopyrightLink | ❌           |
| wall.createComment      | ✅           |
| wall.delete             | ✅           |
| wall.deleteComment      | ❌           |
| wall.edit               | ❌           |
| wall.editComment        | ❌           |
| wall.get                | ✅           |
| wall.getById            | ❌           |
| wall.getComment         | ❌           |
| wall.getComments        | ❌           |
| wall.pin                | ❌           |
| wall.post               | ✅           |
| wall.repost             | ❌           |
| wall.unpin              | ❌           |
