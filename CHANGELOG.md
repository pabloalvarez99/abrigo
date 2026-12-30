# Changelog

## Unreleased

### Free, from today: a blank answer counts as «I do not know»

- The list of what to do before buying anything took a blank question as «no».
  A brazier, another stove, a water heater, a flue nobody has checked and a
  heater nobody has named now each bring their step.
- The free steps start with one line: airing is for a normal day; with an
  alarm, symptoms or any suspicion of monoxide, everyone out and call 131 and
  132. The printed sheet says what to do about symptoms before its warnings.
- The night curtains say to leave vents and air inlets uncovered, and are not
  offered until the questions are answered.

### Carbon monoxide: everyone leaves first, and an unnamed stove closes nothing

- Whoever cannot get out is told to call 132 from where they are, on screen and
  on paper.
- Every text that orders something that burns taken out says «off and cold» in
  the same sentence, the printed sheet included.
- The brazier's short order starts with embers or a warm brazier, and every
  other carbon monoxide warning opens with a short order to leave.
- Any answer that brings a warning brings the order to leave onto the screen.
- The free paraffin steps say when to leave before anything else.
- The carbon monoxide alarm sounding is now reason enough to leave, with nobody
  ill, and nobody goes back in until the emergency services say so (CPSC).
- Fainting, not waking up, or only suspecting carbon monoxide are reasons to
  leave too, and the appliance stays off until a technician has checked it.
- With a brazier lit, «take it out» came before «everyone out». Everyone leaves
  now, ill or not, and calls the fire brigade (132); nobody goes back
  when it has cooled, only when the fire brigade says so.
- «Watch the flame, put it out if it is not blue» says first that with the alarm
  sounding or anybody ill everyone leaves, without putting it out.
- A second stove that burns pellets is asked about by name: whoever heats with
  electricity and keeps one could answer «no» to every fire and be let seal.
- New windows leave out the kitchen and any room with a water heater, as sealing
  gaps already did.
- A refusal over an unchecked flue, or over any other fire, names the carbon
  monoxide alarm too, not only the vents.
- «Air it when cooking» could mean the hood, which can pull the gases of a stove,
  a fireplace or any other fire back in. It says to open a window, and when not to
  use the hood or an extractor fan.
- «Yes, an installer checked the flue» no longer passes to another heater or
  another stove drawn afterwards: it goes back to «I do not know».
- The heat pump is a job that replaces the heater, and the builder's sheet says
  the old heater leaves the house before anything is sealed or insulated.
- «Having the flue checked is not enough» could be read as no need to check it.
- «Do not sleep with it on» no longer hangs on «if you have not said which».
- The builder's sheet now says, beside each job that closes the house, that an
  installer must check the stove and its flue before it, new ones included.
- With a headache, dizziness or nausea at home, one step said to put the fire
  out and air the room before leaving. Every text that names the symptoms now
  says the same: everyone out into the open air, call 131, and nobody stays to
  put anything out or to air the place.
- «I do not know which wood stove» plus a new heater in the plan allowed sealing
  and insulating. It is refused now, as «I do not know which heater» already was.
- Sealing gaps now leaves out the kitchen and any room with a water heater, in
  the name of the measure.
- «That alone is not enough if another flame stays indoors» could be read as
  leave to seal once there is none. It now names the vents too.
- With a brazier indoors and a stove drawing unanswered, the page only asked for
  the drawing. The brazier is named first.
- The English advice on electric heaters now names power strips.

### Fixed: two ways abrigo could advise sealing a house it should not

Both are in `main` at 6c68ce4.

- **An electric heater, a flue answered «yes» and a stove drawing left at «I do
  not know».** Insulating the ceiling was allowed. With a certified stove or a
  salamander drawn it was refused. Not knowing which stove it is now refuses,
  and says so.
- **«I do not know which heater I have».** The page sent it as a paraffin
  heater, so a plan that replaced it could also seal the house. Nothing is
  sealed now, with or without a new heater, until someone says which it is.

The engine takes `"unknown"` for `heater` and for `woodStove`; both fixes need
the page to send it.
