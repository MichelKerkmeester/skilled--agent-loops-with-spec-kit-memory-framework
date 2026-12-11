# Exact per-style mappings, authored from each DESIGN.md's own rules.
P = {
 'oxide': dict(n='01', bundle='oxide-computer-company', mode='dark', page='#0b0e12', fg='#bababb',
  rule='Grey surface steps and 1px slate rules; Phosphor Green only for active states and status; the teal fill pairs with green text.',
  ink=dict(dim='#818284', accent='#00d892', working='#00d892', needs_you='#c58aff', error='#ff6285', failed='#ff6285', stale='#a3a4a5',
   scheduled='#818284', done='#818284', stopped='#818284', recurring='#818284', tile_ink='#00d892', tile_band='#002923',
   code='#dedede', keyword='#c58aff', literal='#a3a4a5', added='#00d892', tab_ink='#dedede', tab_fill='#303235'),
  surf=dict(chrome=['#181a1d','#dedede','#a3a4a5','#c58aff','#00d892','#ff6285'], raised=['#1f2124','#dedede','#a3a4a5','#c58aff','#00d892','#ff6285'], selection=['#303235','#dedede','#bababb','#c58aff','#00d892','#ff7a96'])),
 'warp': dict(n='02', bundle='warp-79714b4e', mode='dark', page='#121212', fg='#e3e2e0',
  rule='Warm grey only; focus shows as brighter ink, never a hue; gold and cobalt only inside code; the blue glow is the one signature, here what needs you.',
  ink=dict(dim='#868684', accent='#faf9f6', working='#b4b4b2', needs_you='#4d9aff', error='#ff5f57', failed='#ff5f57', stale='#b4b4b2',
   scheduled='#868684', done='#868684', stopped='#868684', recurring='#868684', tile_ink='#faf9f6', tile_band='#383838',
   code='#e3e2e0', keyword='#6f839f', literal='#bd9f65', added='#bd9f65', tab_ink='#faf9f6', tab_fill='#2f2f2f'),
  surf=dict(chrome=['#1e1e1d','#faf9f6','#b4b4b2','#4d9aff','#faf9f6','#ff6b63'], raised=['#2f2f2f','#faf9f6','#b4b4b2','#5fa5ff','#faf9f6','#ff6b63'], selection=['#40403f','#faf9f6','#e3e2e0','#7ab6ff','#faf9f6','#ff9a94'])),
 'linear': dict(n='03', bundle='linear', mode='dark', page='#08090a', fg='#d0d6e0',
  rule='Grey hairlines and a grey ink ladder; acid lime only on the active indicator (tab chip, picked bot); teal for what needs you.',
  ink=dict(dim='#8a8f98', accent='#ffffff', working='#8b5cf6', needs_you='#02b8cc', error='#eb5757', failed='#eb5757', stale='#8a8f98',
   scheduled='#8a8f98', done='#8a8f98', stopped='#8a8f98', recurring='#8a8f98', tile_ink='#08090a', tile_band='#e4f222',
   code='#d0d6e0', keyword='#02b8cc', literal='#8b5cf6', added='#27a644', tab_ink='#08090a', tab_fill='#e4f222'),
  surf=dict(chrome=['#0f1011','#ffffff','#8a8f98','#02b8cc','#a78bfa','#eb5757'], raised=['#161718','#ffffff','#8a8f98','#02b8cc','#a78bfa','#eb5757'], selection=['#23252a','#ffffff','#d0d6e0','#22c7da','#b39dfb','#f07272'])),
 'cursor': dict(n='04', bundle='cursor', mode='light', page='#f7f7f4', fg='#26251e',
  rule='Warm cream paper and warm ink; forest green for the selected and focused state; ember only as text punctuation, here what needs you; crimson for failure.',
  ink=dict(dim='#6e6d68', accent='#2c6a50', working='#2c6a50', needs_you='#c03d00', error='#b8244a', failed='#b8244a', stale='#8f6325',
   scheduled='#6e6d68', done='#6e6d68', stopped='#6e6d68', recurring='#6e6d68', tile_ink='#f7f7f4', tile_band='#26251e',
   code='#26251e', keyword='#1f7a5a', literal='#8f6325', added='#1f7a5a', tab_ink='#26251e', tab_fill='#e6e5e0'),
  surf=dict(chrome=['#f2f1ed','#26251e','#5f5e58','#b03a00','#2c6a50','#b8244a'], raised=['#e6e5e0','#26251e','#5f5e58','#a83700','#28604a','#b02246'], selection=['#dddcd6','#26251e','#4f4e49','#a03400','#255a45','#a8203f'])),
 'fingerprint': dict(n='05', bundle='fingerprint', mode='light', page='#fafaf8', fg='#141415',
  rule='Black ink on cream; focus is black, never orange; the one orange marks what needs you; IDE hues only inside code.',
  ink=dict(dim='#6e6f6c', accent='#141415', working='#454542', needs_you='#c23e00', error='#a8201a', failed='#a8201a', stale='#6e6f6c',
   scheduled='#6e6f6c', done='#6e6f6c', stopped='#6e6f6c', recurring='#6e6f6c', tile_ink='#fafaf8', tile_band='#141415',
   code='#141415', keyword='#8a4aa6', literal='#2b7a6c', added='#2e7a3a', tab_ink='#fafaf8', tab_fill='#141415'),
  surf=dict(chrome=['#f0f0ef','#141415','#454542','#be400f','#141415','#a8201a'], raised=['#ffffff','#141415','#454542','#be400f','#141415','#a8201a'], selection=['#e4e5e1','#141415','#2e2e2c','#b33c0e','#141415','#9c1e18'])),
 'claude': dict(n='06', bundle='anthropic', mode='dark', page='#141413', fg='#faf9f5',
  rule='Warm monochrome night: ivory ink on warm near-black, clay as the single accent and only where you must act; no cool blues or greens.',
  ink=dict(dim='#b0aea5', accent='#faf9f5', working='#b0aea5', needs_you='#d97757', error='#e5534b', failed='#e5534b', stale='#e3dacc',
   scheduled='#87867f', done='#87867f', stopped='#87867f', recurring='#87867f', tile_ink='#faf9f5', tile_band='#3d3d3a',
   code='#faf9f5', keyword='#f5e3c7', literal='#b0aea5', added='#e3dacc', tab_ink='#faf9f5', tab_fill='#3d3d3a'),
  surf=dict(chrome=['#1f1e1d','#faf9f5','#b0aea5','#e08a6d','#faf9f5','#f06a62'], raised=['#262624','#faf9f5','#b0aea5','#e3906f','#faf9f5','#f2716a'], selection=['#3d3d3a','#faf9f5','#cfcdc4','#eda083','#faf9f5','#ff958e'])),
}
def lum(h):
    c=[int(h[i:i+2],16)/255 for i in (1,3,5)]
    c=[x/12.92 if x<=0.03928 else ((x+0.055)/1.055)**2.4 for x in c]
    return 0.2126*c[0]+0.7152*c[1]+0.0722*c[2]
def cr(a,b):
    la,lb=sorted([lum(a),lum(b)],reverse=True); return (la+0.05)/(lb+0.05)
if __name__=='__main__':
    skip={'tile_band','tab_fill'}
    for k,p in P.items():
        bad=[f'{r} {h} {cr(h,p["page"]):.2f}' for r,h in p['ink'].items() if r not in skip|{'tile_ink','tab_ink'} and cr(h,p['page'])<4.5]
        bad+= [f'tile {cr(p["ink"]["tile_ink"],p["ink"]["tile_band"]):.2f}' ] if cr(p["ink"]["tile_ink"],p["ink"]["tile_band"])<4.5 else []
        bad+= [f'tab {cr(p["ink"]["tab_ink"],p["ink"]["tab_fill"]):.2f}' ] if cr(p["ink"]["tab_ink"],p["ink"]["tab_fill"])<4.5 else []
        for s,v in p['surf'].items():
            bad+=[f'{s}[{i}] {h} {cr(h,v[0]):.2f}' for i,h in enumerate(v[1:],1) if cr(h,v[0])<4.5]
        print(k, 'fg', f'{cr(p["fg"],p["page"]):.1f}', 'LOW:', bad or 'none')
