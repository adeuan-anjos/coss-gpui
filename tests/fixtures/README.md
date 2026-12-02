# Arquivos dos testes de mídia

Gerados com o FFmpeg (não vai no pacote), pequenos, sem direitos autorais.

- `contador.mp4`: 640×360, 30 qps, 6 s, H.264 **sem quadros B** (`-bf 0`) e AAC.
  O número do quadro em 12 bits (quadrados brancos de 32 px em `x = 16 + 40·bit`,
  `y = 16`, bit 0 à esquerda) e um bipe de 1 kHz de 50 ms a cada segundo. Sem
  quadros B porque o Media Foundation desloca a linha do tempo do vídeo pelo
  atraso de composição (2 quadros com o x264 padrão) e o teste compara o quadro
  na tela com o PTS que o player entregou.
- `sem-audio.mp4`: o mesmo contador, 2 s, sem trilha de áudio.
- `ffv1.mkv`: vídeo FFV1, que o Windows não decodifica (erro de codec).
- `tom.m4a`: 3 s de tom em AAC (música, só áudio).
- `meio-a-meio.jpg`: 64×32, metade esquerda vermelha e direita azul, sem EXIF
  (o teste grava a orientação 6 numa cópia).
- `dois-quadros.gif`: 8×8, dois quadros, laço infinito.

```powershell
ffmpeg -f lavfi -i "color=red:s=32x32,format=yuvj444p" -f lavfi -i "color=blue:s=32x32,format=yuvj444p" -filter_complex hstack -frames:v 1 -q:v 2 meio-a-meio.jpg
ffmpeg -f lavfi -i "color=red:s=8x8:r=2:d=1" -vf "drawbox=x=0:y=0:w=4:h=8:color=blue:t=fill:enable='eq(n,1)'" -loop 0 dois-quadros.gif
```

Comando do contador (PowerShell):

```powershell
$bits = (0..11 | % { "drawbox=x=$(16 + $_*40):y=16:w=32:h=32:color=white:t=fill:enable='eq(mod(floor(n/$([math]::Pow(2,$_))),2),1)'" }) -join ','
ffmpeg -f lavfi -i 'color=c=0x334155:size=640x360:rate=30:duration=6' -f lavfi -i "sine=frequency=1000:sample_rate=48000:duration=6,volume='if(lt(mod(t,1),0.05),1,0)':eval=frame" -vf "drawbox=x=8:y=8:w=496:h=48:color=black:t=fill,$bits" -c:v libx264 -bf 0 -pix_fmt yuv420p -g 30 -c:a aac -b:a 48k -shortest contador.mp4
```
