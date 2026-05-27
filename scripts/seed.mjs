/**
 * The Rift — Champion Seed Script
 *
 * Fetches live champion data from Riot's Data Dragon CDN, then populates
 * MongoDB with one user per champion, in-character posts, and lore friendships.
 *
 * Usage:
 *   cd scripts && npm install && npm run seed
 *
 * All champion accounts use password: summoner123
 */

import { MongoClient } from 'mongodb';
import bcrypt from 'bcryptjs';
import { RELATIONSHIPS } from './relationships.mjs';

const MONGODB_URI = process.env.MONGODB_URI || 'mongodb://localhost:27017';
const DB_NAME = 'social_app';

// ── In-character posts for major champions ──────────────────────────────────
const CHAMPION_POSTS = {
  Ahri: [
    "Does anyone else feel like their heart isn't quite their own? No? Just me. 🦊",
    "Nine tails, one compass. I keep searching for what I am. Ionia doesn't have the answer. Maybe you do.",
  ],
  Annie: [
    "Tibbers says hi! He's feeling *particularly* warm today. Don't make him mad. 🐻🔥",
    "Daddy's taking me to the market tomorrow. I wonder if there will be anyone to play with.",
  ],
  Ashe: [
    "The Freljord doesn't forgive weakness. Neither do I. Proud to stand with my people today.",
    "An arrow never lies about where it's going. People could learn from that.",
  ],
  AurelionSol: [
    "I created the stars. Every single one. You're welcome. (Zoe, stop using them as toys.)",
    "They 'gifted' me this crown and called it an honor. Five thousand years later I am still furious about it.",
  ],
  Blitzcrank: [
    "GRABBING. IS. LOVE. GRABBING. IS. LIFE.",
    "My steam-powered heart runs warmer than most organic ones. I find this meaningful.",
  ],
  Brand: [
    "They imprisoned the flame inside a man. Inconvenient for him. Temporary for me.",
    "Everything burns eventually. I simply accelerate the timeline.",
  ],
  Caitlyn: [
    "Another day, another cuffed criminal. Jinx — I know you're reading this.",
    "Piltover doesn't police itself. Good thing I'm here with excellent hat and superior aim.",
  ],
  Cassiopeia: [
    "Shurima promised power and delivered... transformation. I am choosing to see this as a net positive.",
    "Katarina keeps borrowing my mirror. I have venomous reflexes, sister. Remember that.",
  ],
  Darius: [
    "Noxus does not kneel.",
    "My brother keeps posting thirst traps for his axe-throwing. I raised him poorly.",
  ],
  Diana: [
    "They called the moonlight heresy. They will learn otherwise.",
    "Leona and I have a complicated relationship. Like the moon and sun — beautiful, distant, and occasionally trying to eclipse each other.",
  ],
  Draven: [
    "Welcome to the League of Draven. Population: me, and everyone who came to watch me.",
    "Guess who got MVP again? D-R-A-V-E-N. You're welcome, Noxus. You're welcome, world.",
  ],
  Ekko: [
    "Zaun doesn't have to be this way. I'll prove it. Give me enough time — and I have plenty.",
    "Rewound that moment four times. Still perfect. Z-Drive says I'm overusing it. Z-Drive can deal with it.",
  ],
  Ezreal: [
    "Just mapped three unexplored ruins before breakfast. Not to brag. I am absolutely bragging.",
    "Taric says I'm 'reckless.' I prefer 'boldly spontaneous.' Also I already escaped before he could finish the sentence.",
  ],
  Fizz: [
    "Stole a fish from a merchant, found a new tide pool, and heard the deep ones whisper my name. Productive morning.",
    "Surface dwellers are so dramatic about a little saltwater. Some of us thrive.",
  ],
  Garen: [
    "DEMACIAAAA!",
    "Justice is not complicated. It simply requires the will to act. And a very large sword.",
  ],
  Gragas: [
    "Brewed a new batch today. Tasted it. Woke up three days later in two different kingdoms. 10/10 would brew again.",
    "They say I have a drinking problem. I say I have a drinking *gift*. Completely different.",
  ],
  Jinx: [
    "BOOM. Another explosion! This is fine! Everything is fine! Love this! 💥💥💥",
    "Vi thinks she can stop me. That's adorable. (Miss you, sis. Don't tell anyone I said that.)",
  ],
  Jhin: [
    "The fourth shot always hits hardest. Like a punchline the audience never saw coming. That's not violence. That's *craft.*",
    "Art is not merely expression. It is a statement. Every performance I give is the only honest thing in the world.",
  ],
  Katarina: [
    "Another contract fulfilled. Details: classified. I'm thinking about a vacation. Somewhere with fewer witnesses.",
    "Cassiopeia borrowed my mirror *again.* I have very sharp things within arm's reach at all times. CASSIOPEIA.",
  ],
  Leona: [
    "The sun rises. I rise with it. Shield raised. Diana — don't start.",
    "Targon's summit at dawn is breathtaking. Especially when you've just focused sunlight into something that needed to be on fire.",
  ],
  Lissandra: [
    "The Freljord's true history is written in ice. Most cannot read it. That is entirely by design.",
    "Avarosa, Serylda, and I had our disagreements. I alone remain. Make of that what you will.",
  ],
  Lux: [
    "Had to hide my magic again today. The hardest part of being a Demacian mage isn't the power — it's the silence.",
    "Garen found my light journal. Denied everything. He didn't look convinced. This is *fine.*",
  ],
  MissFortune: [
    "Bilgewater has a new reckoning on the horizon. Gangplank — I haven't forgotten. I never forget.",
    "Some people collect gold. I collect debts and the addresses of people who owe them.",
  ],
  Morgana: [
    "They call me fallen. I call myself *honest.* There's a difference, Kayle.",
    "I've been chained to divine judgment long enough to know it isn't always just. The chains are looser now.",
  ],
  Nami: [
    "The surface world is strange and loud and absolutely nothing like the Marai warned me about. I love it.",
    "If you see a glowing tidecaller wandering near the docks looking confused by land-roads — please just point her toward the ocean.",
  ],
  Nautilus: [
    "I remember everything about the night they left me at the bottom. Everything. The cold. The silence. The weight.",
    "The anchor is not a weapon. It is a reminder of what people are willing to do to each other.",
  ],
  Nunu: [
    "Willump and I built the BEST snow fort in all of Freljord today!! (Willump says GRAAAA which means hello 🐻‍❄️)",
    "We found Amumu's profile!! We're going to be his friend!! Willump is VERY excited and so am I!!",
  ],
  Pyke: [
    "I remember their names. Every single one. They should remember mine.",
    "The list is long. It's getting shorter. Or is it longer? Both. It's both.",
  ],
  Rakan: [
    "Life is a dance! A beautiful, chaotic, completely reckless feather-filled dance! (Xayah told me to stop saying this but I simply will not.)",
    "Some fight for duty. Some fight for glory. I fight for love. Also style. Mostly style, if I'm being honest.",
  ],
  Shen: [
    "The eye of Twilight watches. Balance is not passive — it is a choice made again, every day.",
    "Zed has been leaving messages. I haven't responded. The silence is also a message.",
  ],
  Taric: [
    "Gems. Are. Truly. Outrageous.",
    "Ezreal fell into another cursed ruin today. I carried him out. Again. He thanked me by stealing a small artifact. Again.",
  ],
  Teemo: [
    "Another mushroom planted. Another corner of the map secured for the innocent. (The mushrooms are for the innocent. The screaming is from everyone else.)",
    "Scouting report: everything within 500 yards is mine now. That's all the report. Thank you for attending.",
  ],
  Thresh: [
    "Every soul has a price. Most never realize they've already paid it. My lantern is always open. Come closer.",
    "I do not hunt. I *collect.* There is an important philosophical distinction and I will not elaborate further.",
  ],
  TwistedFate: [
    "The cards never lie. Though I sometimes help them along. There's a difference. It's called *talent.*",
    "Graves is still furious about Onscreen. Let it go, Malcolm. The cards were stacked against you from the start. That's my job.",
  ],
  Vi: [
    "Jinx, I'm going to find you. And then I'm going to hug you so hard you cannot physically detonate anything.",
    "Piltover enforcer life: 90% paperwork, 10% punching. I have been aggressively optimizing this ratio.",
  ],
  Vladimir: [
    "Blood is simply a resource. Like gold, or time, or the tears of people who underestimated me. I have plenty of all of them.",
    "They keep asking if I'm a vampire. I prefer *hemomancer.* It's classier. Also I am clearly not a bat.",
  ],
  Xayah: [
    "Every feather has a purpose. Every fight has a cost. We will free our kind or we will not stop trying.",
    "Rakan is being theatrical again. I love him for it. Don't tell him I said that — he'll only get worse.",
  ],
  Yasuo: [
    "An ill wind blows.",
    "The sword remembers what the mind forgets. I carry both burdens. I would not have it any other way.",
  ],
  Yone: [
    "I have walked the path between life and death. What I brought back changed me. What I left behind changed Yasuo.",
    "The azakana that wore my face is gone. I remain. I am still deciding what that means.",
  ],
  Zed: [
    "Shadow cannot exist without light. I chose the more honest path. Shen will understand this eventually.",
    "My disciples grow stronger. The shadow's reach extends. Shen still won't return my calls. His loss.",
  ],
  Zoe: [
    "Spacetime is SO FUNNY you guys. Yesterday is tomorrow and tomorrow was like three Aspects ago lmaooo ✨",
    "Aurelion Sol says I'm annoying. Okay so I *did* borrow his whole star thing but it was for a good cause and also it looked cool.",
  ],
  Amumu: [
    "Nobody wanted to play today either. Or yesterday. The curse persists. Perhaps forever. Probably forever.",
    "I heard Nunu is also sometimes lonely. Maybe we could be lonely together? Is that how friendship works? I wouldn't know.",
  ],
  Alistar: [
    "They chained me. They broke my herd. Now these chains are dust and I remember *everything.*",
    "You think you can contain me? I am the one who decides what gets contained around here.",
  ],
  Taliyah: [
    "The stones remember where you've been. I'm still figuring out where I'm going. One wall at a time.",
    "Yasuo taught me that the wind doesn't know where it's going either. That helped, somehow.",
  ],
  Kayle: [
    "Judgment is not cruelty. It is precision. Morgana has always been too soft to understand this.",
    "The Righteous shall inherit what they earn. I keep a very detailed ledger.",
  ],
  Braum: [
    "A Freljordian does not run from the cold. The cold runs from them! Come, share some milk! 🧊",
    "My shield has never broken. My spirit has never wavered. My mustache has never faltered. These are facts.",
  ],
};

// ── Tag-based post pools (fallback for unlisted champions) ──────────────────
const TAG_POSTS = {
  Mage: [
    "The arcane is not power — it is responsibility. I handle it accordingly.",
    "Another theorem proven. Another boundary pushed. The magic never gets boring.",
    "They say great power corrupts. They simply haven't learned to listen to it properly.",
    "Three new scrolls completed before noon. Some might call that excessive. I call it efficient.",
  ],
  Assassin: [
    "The target is acquired. The rest is technique.",
    "Nobody sees me until I want them to. That's not arrogance. That's craft.",
    "Silence has its own vocabulary. I am fluent.",
    "Another name crossed off. Progress is progress.",
  ],
  Fighter: [
    "The training ground is never truly empty if you care enough to be there.",
    "Victory isn't given. It's carved, slowly and deliberately, from the stone of resistance.",
    "Fought three challengers this week. No regrets. No equal.",
    "The weight of a weapon is nothing compared to the weight of what it represents.",
  ],
  Tank: [
    "My job is simple: stand between my friends and whatever wants to hurt them. I do not tire.",
    "They always aim for me first. Good. That means they're not aiming at anyone else.",
    "A shield is only as strong as the will behind it. My will has never wavered.",
    "The front line is not a punishment. It is a privilege.",
  ],
  Marksman: [
    "Precision is everything. At range. Up close. In life. Especially in life.",
    "Calculated a 1200-range shot today. Perfect. As expected.",
    "Every miss teaches. I do not miss often. I do not miss twice.",
    "Distance is a tool. I use every tool available to me.",
  ],
  Support: [
    "My allies got all the credit. I got them home alive. I'll take that trade every time.",
    "They call it support like it's a lesser role. I call it keeping everyone breathing while they get the glory.",
    "Sometimes the most powerful thing you can do is make sure someone else can do their job.",
    "Today I saved four lives and received credit for zero of them. Sounds about right.",
  ],
};

function getTagPosts(champ) {
  const pool = [];
  for (const tag of champ.tags) {
    if (TAG_POSTS[tag]) pool.push(...TAG_POSTS[tag]);
  }
  if (pool.length === 0) {
    return [`The ${champ.title} life is not for everyone. Luckily, I am not everyone.`];
  }
  // Return 2 non-duplicate posts from the pool
  const shuffled = pool.sort(() => Math.random() - 0.5);
  return [...new Set(shuffled)].slice(0, 2);
}

// ── Main ────────────────────────────────────────────────────────────────────
async function main() {
  // Fetch latest patch + champion data from DDragon
  console.log('Fetching champion data from DDragon...');
  const versions = await fetch('https://ddragon.leagueoflegends.com/api/versions.json').then(r => r.json());
  const version = versions[0];
  console.log(`Using patch ${version}`);

  const champJson = await fetch(
    `https://ddragon.leagueoflegends.com/cdn/${version}/data/en_US/champion.json`
  ).then(r => r.json());
  const champions = Object.values(champJson.data);
  console.log(`Loaded ${champions.length} champions`);

  // Connect to MongoDB
  const client = new MongoClient(MONGODB_URI);
  await client.connect();
  const db = client.db(DB_NAME);

  // Clear existing data
  await Promise.all([
    db.collection('users').deleteMany({}),
    db.collection('posts').deleteMany({}),
    db.collection('friends').deleteMany({}),
  ]);
  console.log('Cleared existing collections');

  // Hash password once (cost 4 — intentionally weak, matches backend)
  const passwordHash = await bcrypt.hash('summoner123', 4);

  // Insert all champion users
  const userDocs = champions.map(champ => ({
    username: champ.id,
    email: `${champ.id.toLowerCase()}@rift.gg`,
    password_hash: passwordHash,
    profile_picture: `https://ddragon.leagueoflegends.com/cdn/${version}/img/champion/${champ.id}.png`,
    bio: champ.blurb,
    is_private: false,
    is_admin: false,
    created_at: new Date(),
  }));

  const insertResult = await db.collection('users').insertMany(userDocs);

  // Map champion ID → MongoDB ObjectId
  const champToUserId = {};
  champions.forEach((champ, i) => {
    champToUserId[champ.id] = insertResult.insertedIds[i];
  });
  console.log(`Created ${champions.length} champion users`);

  // Create posts
  const now = Date.now();
  const week = 7 * 24 * 60 * 60 * 1000;
  const postDocs = [];

  for (const champ of champions) {
    const authorId = champToUserId[champ.id];
    const posts = CHAMPION_POSTS[champ.id] ?? getTagPosts(champ);

    for (const content of posts) {
      postDocs.push({
        author_id: authorId,
        content,
        image_url: null,
        // Scatter posts randomly across the last week
        created_at: new Date(now - Math.random() * week),
      });
    }
  }

  await db.collection('posts').insertMany(postDocs);
  console.log(`Created ${postDocs.length} posts`);

  // Create friendships
  const friendDocs = [];
  const seen = new Set();

  for (const [champId, allies] of Object.entries(RELATIONSHIPS)) {
    const fromId = champToUserId[champId];
    if (!fromId) {
      console.warn(`  ⚠ Unknown champion in relationships: ${champId}`);
      continue;
    }

    for (const allyId of allies) {
      const toId = champToUserId[allyId];
      if (!toId) {
        console.warn(`  ⚠ Unknown champion ally: ${allyId}`);
        continue;
      }

      // Deduplicate — RELATIONSHIPS may have both directions
      const key = [fromId.toString(), toId.toString()].sort().join(':');
      if (seen.has(key)) continue;
      seen.add(key);

      // Store both directions so friend-of queries stay simple
      friendDocs.push(
        { from_user_id: fromId, to_user_id: toId, status: 'accepted', created_at: new Date() },
        { from_user_id: toId, to_user_id: fromId, status: 'accepted', created_at: new Date() }
      );
    }
  }

  if (friendDocs.length > 0) {
    await db.collection('friends').insertMany(friendDocs);
  }
  console.log(`Created ${friendDocs.length} friendship records (${friendDocs.length / 2} pairs)`);

  await client.close();

  console.log('\n✅ The Rift is ready!');
  console.log(`   ${champions.length} champions seeded`);
  console.log(`   ${postDocs.length} posts created`);
  console.log(`   Default password: summoner123`);
  console.log(`   Login at http://localhost:5173`);
}

main().catch(err => {
  console.error(err);
  process.exit(1);
});
