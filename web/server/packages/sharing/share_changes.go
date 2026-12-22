package sharing

import (
	"crypto/rand"
	"encoding/hex"
	"maps"

	"wharf/changes"
)

type ShareChanges struct {
	book *ShareBook
}

func (changes ShareChanges) MakeWay(from *SharePlace, to SharePlace) {
	changes.makeWay(from, to)
}

func (changes ShareChanges) Moved(from SharePlace, to SharePlace) {
	changes.moved(from, to)
}

func (changes ShareChanges) Gone(place SharePlace) {
	changes.gone(place)
}

func (changes ShareChanges) ForgetPerson(key string) {
	changes.forgetPerson(key)
}

func (changes ShareChanges) forgetPerson(key string) {
	changes.keep(func(share Share) bool {
		return share.Place.Owner != key
	})
	changes.unshare(key)
	changes.keep(Share.IsOpen)
}

func (changes ShareChanges) unshare(key string) {
	for _, share := range changes.book.Shares {
		delete(share.People, key)
	}
}

func (changes ShareChanges) CloseDrive(drive string) {
	changes.closeDrive(drive)
}

func (changes ShareChanges) SetAll(chosen []SharePlace, everyone *string, people map[string]string) {
	changes.setAll(chosen, everyone, people)
}

func (changes ShareChanges) setAll(chosen []SharePlace, everyone *string, people map[string]string) {
	for _, place := range chosen {
		changes.set(place, everyone, people)
	}
}

func (changes ShareChanges) set(place SharePlace, everyone *string, people map[string]string) {
	share := changes.shareFor(place)
	share.Everyone = everyone
	share.People = changes.withoutOwner(people, place.Owner)
	changes.keep(func(other Share) bool {
		return other.Place != place
	})
	changes.book.Shares = append(changes.book.Shares, share)
	changes.keep(Share.IsOpen)
}

func (changes ShareChanges) shareFor(place SharePlace) Share {
	known, found := changes.book.At(place)
	if found {
		return Share{Id: known.Id, Label: known.Label, Place: place}
	}
	return Share{Id: changes.freshId(), Label: changes.freeLabel(place), Place: place}
}

func (ShareChanges) withoutOwner(people map[string]string, owner string) map[string]string {
	kept := maps.Clone(people)
	delete(kept, owner)
	return kept
}

func (ShareChanges) idBytes() int {
	return 16
}

func (changes ShareChanges) freshId() string {
	random := make([]byte, changes.idBytes())
	rand.Read(random)
	return hex.EncodeToString(random)
}

func (changes ShareChanges) makeWay(from *SharePlace, to SharePlace) {
	changes.keep(func(share Share) bool {
		return changes.comesAlong(from, share) || !to.MayHold(share.Place)
	})
}

func (changes ShareChanges) moved(from SharePlace, to SharePlace) {
	changes.makeWay(&from, to)
	changes.makeWay(&from, from)
	label := changes.freeLabel(to)
	renamed := from.Name() != to.Name() || from.Drive != to.Drive
	for index := range changes.book.Shares {
		changes.move(&changes.book.Shares[index], from, to, changes.newLabel(label, renamed))
	}
}

func (changes ShareChanges) gone(place SharePlace) {
	changes.keep(func(share Share) bool {
		return !place.MayHold(share.Place)
	})
}

func (changes ShareChanges) closeDrive(drive string) {
	changes.keep(func(share Share) bool {
		return share.Place.Drive != drive
	})
}

func (ShareChanges) comesAlong(from *SharePlace, share Share) bool {
	return from != nil && from.Holds(share.Place)
}

func (ShareChanges) newLabel(label string, renamed bool) string {
	if !renamed {
		return ""
	}
	return label
}

func (ShareChanges) move(share *Share, from SharePlace, to SharePlace, label string) {
	if share.Place == from && label != "" {
		share.Label = label
	}
	place, moved := share.Place.Moved(from, to)
	if moved {
		share.Place = place
	}
}

func (changes ShareChanges) keep(wanted func(Share) bool) {
	kept := []Share{}
	for _, share := range changes.book.Shares {
		kept = append(kept, changes.ifWanted(share, wanted)...)
	}
	changes.book.Shares = kept
}

func (ShareChanges) ifWanted(share Share, wanted func(Share) bool) []Share {
	if !wanted(share) {
		return []Share{}
	}
	return []Share{share}
}

func (shares ShareChanges) freeLabel(place SharePlace) string {
	names := changes.FreeName{}
	label := place.Name()
	for number := names.FirstNumber(); shares.isTaken(place.Drive, label); number++ {
		label = names.Candidate(place.Name(), number)
	}
	return label
}

func (changes ShareChanges) isTaken(drive string, label string) bool {
	for _, share := range changes.book.Shares {
		if share.Place.Drive == drive && share.Label == label {
			return true
		}
	}
	return false
}
