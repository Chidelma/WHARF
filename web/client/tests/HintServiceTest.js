@Test(HintTestSetup, {"partition":"tests"})
export default class HintServiceTest {
  static MIDDLE = { left: 500, right: 540, width: 40, top: 100, bottom: 140 }
  static LEFT = { left: 10, right: 50, width: 40, top: 100, bottom: 140 }
  static CORNER = { left: 950, right: 990, width: 40, top: 750, bottom: 790 }

  icon({ label = 'Copy', text = '', box = HintServiceTest.MIDDLE, keyboard = true } = {}) {
    const icon = {
      innerText: text,
      ownerDocument: { documentElement: { clientWidth: 1000, clientHeight: 800 } },
      closest: () => icon,
      matches: () => keyboard,
      getAttribute: () => label,
      getBoundingClientRect: () => box,
    }
    return icon
  }

  pointed(target, pointerType = 'mouse') {
    const service = this.construct(HintService)
    service.point({ target, pointerType })
    return service
  }

  testAnIconShowsItsName() {
    Assert.equals('Copy', this.pointed(this.icon()).hint.text)
  }

  testTheHintIsBelowTheMiddleOfTheIcon() {
    const { side, edge, style } = this.pointed(this.icon()).hint
    Assert.equals('middle below left: 520px; top: 146px', `${side} ${edge} ${style}`)
  }

  testAnIconAtTheLeftKeepsTheHintOnThePage() {
    const { side, style } = this.pointed(this.icon({ box: HintServiceTest.LEFT })).hint
    Assert.equals('start left: 10px; top: 146px', `${side} ${style}`)
  }

  testAnIconInTheCornerShowsTheHintAbove() {
    const { side, edge, style } = this.pointed(this.icon({ box: HintServiceTest.CORNER })).hint
    Assert.equals('end above left: 990px; top: 744px', `${side} ${edge} ${style}`)
  }

  testAButtonThatShowsItsNameHasNoHint() {
    Assert.equals(null, this.pointed(this.icon({ text: 'Copy' })).hint)
  }

  testOtherPartsOfThePageHaveNoHint() {
    Assert.equals(null, this.pointed({ closest: () => null }).hint)
  }

  testAFingerShowsNoHint() {
    Assert.equals(null, this.pointed(this.icon(), 'touch').hint)
  }

  testTheKeyboardShowsTheName() {
    const service = this.construct(HintService)
    service.focus({ target: this.icon({ label: 'Paste' }) })
    Assert.equals('Paste', service.hint.text)
  }

  testAClickDoesNotKeepTheHint() {
    const service = this.pointed(this.icon())
    service.focus({ target: this.icon({ keyboard: false }) })
    Assert.equals(null, service.hint)
  }

  testLeavingThePageHidesTheHint() {
    const service = this.pointed(this.icon())
    service.leave({ relatedTarget: null })
    Assert.equals(null, service.hint)
  }

  testMovingInsideThePageKeepsTheHint() {
    const service = this.pointed(this.icon())
    service.leave({ relatedTarget: {} })
    Assert.equals('Copy', service.hint.text)
  }

  testEscapeHidesTheHint() {
    const service = this.pointed(this.icon())
    service.hide(null)
    Assert.equals(null, service.hint)
  }
}
