<GameProjectFile>
  <PropertyGroup Type="Node" Name="typhoon" ID="8f0dfbd6-da96-41ed-b53e-ec45df820866" Version="2.3.2.3" />
  <Content ctype="GameProjectContent">
    <Content>
      <Animation Duration="15" Speed="1.0000">
        <Timeline ActionTag="-1391772515" Property="Position">
          <PointFrame FrameIndex="0" X="6.4419" Y="-6.4208">
            <EasingData Type="0" />
          </PointFrame>
          <PointFrame FrameIndex="5" X="109.0471" Y="-141.0709">
            <EasingData Type="0" />
          </PointFrame>
          <PointFrame FrameIndex="10" X="86.5964" Y="153.8646">
            <EasingData Type="0" />
          </PointFrame>
          <PointFrame FrameIndex="15" X="6.4419" Y="-6.4208">
            <EasingData Type="0" />
          </PointFrame>
        </Timeline>
        <Timeline ActionTag="-1391772515" Property="Scale">
          <ScaleFrame FrameIndex="0" X="2.3849" Y="2.3849">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="5" X="2.3849" Y="2.3849">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="10" X="2.3849" Y="2.3849">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="15" X="2.3849" Y="2.3849">
            <EasingData Type="0" />
          </ScaleFrame>
        </Timeline>
        <Timeline ActionTag="-1391772515" Property="RotationSkew">
          <ScaleFrame FrameIndex="0" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="5" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="10" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="15" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </ScaleFrame>
        </Timeline>
      </Animation>
      <AnimationList>
        <AnimationInfo Name="hit" StartIndex="0" EndIndex="15">
          <RenderColor A="150" R="147" G="112" B="219" />
        </AnimationInfo>
      </AnimationList>
      <ObjectData Name="Node" ctype="GameNodeObjectData">
        <Size X="0.0000" Y="0.0000" />
        <Children>
          <AbstractNodeData Name="Particle_1" ActionTag="-1384910264" Tag="6" IconVisible="True" LeftMargin="-2.5000" RightMargin="2.5000" TopMargin="-3.5000" BottomMargin="3.5000" ctype="ParticleObjectData">
            <Size X="0.0000" Y="0.0000" />
            <Children>
              <AbstractNodeData Name="bubble_1" ActionTag="-1391772515" Alpha="127" Tag="17" IconVisible="False" LeftMargin="-243.5581" RightMargin="-256.4419" TopMargin="-194.5792" BottomMargin="-207.4208" ctype="SpriteObjectData">
                <Size X="500.0000" Y="402.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="6.4419" Y="-6.4208" />
                <Scale ScaleX="2.3849" ScaleY="2.3849" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition />
                <PreSize X="0.0000" Y="0.0000" />
                <FileData Type="Normal" Path="particles/bubble.png" Plist="" />
                <BlendFunc Src="1" Dst="771" />
              </AbstractNodeData>
            </Children>
            <AnchorPoint />
            <Position X="-2.5000" Y="3.5000" />
            <Scale ScaleX="1.0000" ScaleY="1.0000" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FileData Type="Normal" Path="particles/particle_typhoon.plist" Plist="" />
            <BlendFunc Src="770" Dst="1" />
          </AbstractNodeData>
        </Children>
      </ObjectData>
    </Content>
  </Content>
</GameProjectFile>