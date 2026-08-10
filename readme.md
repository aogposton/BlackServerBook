# Black Server Book | BSB 

BSB is a relationship-first todo app that helps you remember the people you are
doing things with.

![BSB Basic](./docs/basic.png)

# Inspiration 

## Tables and Tickets 

In my life, there has only been one place where relationships actually made
sense. And that was when I worked in a restaurant as a server. At my restaurant,
servers used a ticket book to keep track of all the order for each table. As I
wrote the ticket, I could write down notes about the person's preferences, like
how they really really really wanted a dark waffle. Then when I picked up the
food, I could envision their reaction to the food and make adjustments as
needed. I even remembered details and encounters with people months later when
they returned for another meal.

Outside of the restaurant, however, I can barely feel a connection to people.
Even my closest friends feel like strangers.

So, I built a tool to bring that same "Tables and Tickets" to my personal and
professional life.

# Get Started

Its currently live at https://app.blackserverbook.com

# How it works 

BSB is a todo list where each task (called a moment) is tied to
someone/something (called an entity). Over time, you will see the story of your
relationships. 

## Basic Usage 

In an empty account, you'll see the "self" on the all tab. Thats you. If you
type an task there.. it means you are doing something for yourself. Type
something and press enter. Done.

![BSB Basic](./docs/entity.png)

You can use the "@" symbol to give the task an entity for when youre doing
something for/with another person. So, you can type things like:

- `Get @derick ice for party`
- `Go to Johns`


## Basic Entities

When you create a moment that contains an entity, the entity pops up in the
side bar. You can click on that entity to see all the moments you have to
complete or have already completed. You can all see the story of all your
interactions with that entity as well as all the infomration youve collected on
it/them (see ;i; under moment types).

![BSB Basic](./docs/details.png)

### what actually is an entity? 

Any person, place, thing, group, company,
etc... you are doing something for. The initial mindset shift will cause
friction for sure. But the more you use it, the more it becomes obvious. "Call
mom" is with @mom. "pick up mail" is for @self. "Give presentation to the
@board". "Feed @jeromy". 

### What if there is more than one entity involved?

Add them all.. the moment will be captured in each entity's list and when
completed one place will be completed for everyone. Then, it will show up in
the history of all the entities listed.


# Intermediate Usage

## Normal Todo Features 

Each moment can have:
- due date: obvious
- tags: usual 
- priority: L/M/H
- project: to group your moments "survive summer break" or "capstone graduation
  assignment"

## Advanced Todo Features 

Each moment also has:
- dependencies: this tells the moment it cannot be completed unless another moment is first completed.
- scheduling (wait and until): `wait/scheduled at` tells the moment not to show
  up on any list until the specified date. `Until` tells the moment to fall off
  the list after a specified time. 

## Moment Types

Each moment can be 1 of 5 types:
- task: ol' faithful. You know it, you love it.
- promises: a task that _someone else_ is doing which you are waiting for. The
  mental model is that someone has made you a promise to do something. I use
  them most often to track stuff like an email that I need to
  know the answer of before I can move on to other tasks.   
- note: a note is best used for observations. Notes sit outside of the task
  list, but can still be refenced quickly. They also can hold gravity and
  reactions (see below).
- info: like a note, but only shows up in the entity's info page. Its for
  things like numbers, preferences, dog names.. anything you quickly learn
  about an entity.
- momentos: These are repeated tasks that belong to one specific entity. Its
  your "call mom on sundays" or "John's anniversary day" or "write 3 things
  your grateful for weekly".

## HOW DO I MAKE A TRADITIONAL LIST?

Unlike a traditional todo app, BSB asks you to make people the primary
aggregator of your tasks. This means if you do things for your mom and your
boss, each of them will have their own list (seen in the sidebar). Tasks can be
tied together in a "project" or given multiple tags if you need to create
organized lists centered around specific themes or goals.

## HOW DO I MAKE A SUBLIST??

Instead of sublists, BSB uses dependencies. This allows you to create a task
that cannot be completed unless another task is completed first. 

# Relational Features

## Distance, Gravity and Reaction

Each entity gets a score (distance) that estimates the closeness each entity
has to you. 

![BSB Basic](./docs/grav.png)

When you input a moment, in the advanced tab you can set the gravity of a moment to
tell BSB how YOU felt about the moment. Its not meant to be scientific but more
of a vibe check. A positive value says "This is hard/important/desireable/fun",
and negative says "This is unimportant/undesireable/boring/simple".

Reactions, on the other hand is how they entity responded to the moment.

## Examples
- "Call @mom": this might have a gravity of -5 (cause I dont really want to do it...) but
a reaction of 10 cause she loves when I call.
- "Pickup meds for @Jason on the way home": This could be a 5 cause you really
  want to help Jason.. but when you drop off his medicine he yells at you and
  calls you names, so you set his reaction as a -5. Doesn't mean you dont do it
  again, cause maybe Jason cant control his anger. But it is a data point worth
  collecting.

By default, gravity and reaction are both 0.

# Other Features

## On the Fly

In a restaurant, sometimes your customer is right on the edge of walking out and
you have to get them an order right now! So, you can say "make a xxxx on the
fly" to tell the cooks, "stop what youre doing and make this or we will lose
money". I built this button to replicate those times. 

When you press the "On the fly" button and give it a single task, you must
complete that task now. Once its down, you get your screen back.


## Views

The views are different ways to see the moments and entities you have collected.

- All: Every uncompleted moment (currently visible)
- Self: all moments for/with you
- Expedite: A list of your moments order by weighted criteria to give you the
  most likely next task to work on
- Due: moments past their due date
- Scheduled: moments that are not on your active lists but have a scheduled time to show up
- Missed: moments that have fallen off you active list due to passing their "until" date
- Blocking: moments with dependencies. This view has a graph view for viewing a
  DAG of your duties. You could use A* to calculate the most optimal task
  completion task.. if you didnt have skill issues
- Notes: all your notes
- Recently deleted: all moments are soft deleted and show up here before complete removal
- Momentos: all recurring personal moments (momentos)

# Nerdy stuff

The technological foundations of this application come from other apps I really
admire and enjoy

## Inputs like Taskwarrior

Taskwarrior is perhaps the best todo app of all time. BSB's replicates,
directly, the Taskwarrior input system in order to make input particularly
simple. So, in the input bar you can use:
- `deps:` -- set dependencies
- `unti:` -- fall off list at date 
- `wait:` -- show up on list at date
- `due:` -- due date
- `@entity` -- sets entity
- `@"entity"` -- sets entity (with space)
- `;i;` -- change moment type to info
- `;n;` -- change moment type to note 
- `;p;` -- change moment type to promise 

## Task urgency engine like Taskwarrior
Taskwarrior is so good, I borrowed 2 features from them. The second feature is
hidden in the expedite view on the sidebar. That shows a list of your tasks in
the order that they should be done. It takes into consideration all the
information you have input about the task including its dependencies and its
due date and is pretty dang good at giving you the next thing to work on at any
given time.

## offline-first like Obsidian

BSB doesnt sync data by default. Anything you do with the app is only on your
machine. For multi-device support, though, you'll need to sign up for an
account. Even then, you can continue to edit your vault while offline and it
will be synced when you get back online.

## Ticktick style Markdown Description Editor

In the advanced tab, users can
input markdown into the
description field. The description
field can also be expanded to a
full screen for deeper writing
sessions.

# Next Features Considered 

- easy export and import
- flatfile local vaults
- native mobile applications
- e2e encryption for sync vaults
- CLI application for commandline tooling
- mcp server for AI tooling

