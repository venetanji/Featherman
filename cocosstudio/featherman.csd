<GameProjectFile>
  <PropertyGroup Type="Node" Name="featherman" ID="24c645b5-9e64-47fb-94cb-83b49f154e5b" Version="2.3.2.3" />
  <Content ctype="GameProjectContent">
    <Content>
      <Animation Duration="100" Speed="1.0000">
        <Timeline ActionTag="-1539082776" Property="RotationSkew">
          <ScaleFrame FrameIndex="40" X="-8.3348" Y="-8.3485">
            <EasingData Type="2" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="55" X="-2.6198" Y="-2.6354">
            <EasingData Type="2" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="70" X="-8.3348" Y="-8.3485">
            <EasingData Type="2" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="85" X="-2.6198" Y="-2.6354">
            <EasingData Type="2" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="100" X="-8.3348" Y="-8.3485">
            <EasingData Type="2" />
          </ScaleFrame>
        </Timeline>
        <Timeline ActionTag="703047519" Property="Scale">
          <ScaleFrame FrameIndex="0" X="0.1200" Y="0.1146">
            <EasingData Type="2" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="7" X="1.0000" Y="0.3000">
            <EasingData Type="1" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="12" X="1.0475" Y="1.0000">
            <EasingData Type="2" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="75" X="1.0475" Y="1.0000">
            <EasingData Type="2" />
          </ScaleFrame>
        </Timeline>
        <Timeline ActionTag="703047519" Property="RotationSkew">
          <ScaleFrame FrameIndex="0" X="-6.0000" Y="-6.0000">
            <EasingData Type="0" />
          </ScaleFrame>
        </Timeline>
        <Timeline ActionTag="703047519" Property="FileData">
          <TextureFrame FrameIndex="0" Tween="False">
            <TextureFile Type="MarkedSubImage" Path="spritesheets/inGameUi/quest/eye.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
          </TextureFrame>
        </Timeline>
        <Timeline ActionTag="2008842401" Property="Position">
          <PointFrame FrameIndex="0" X="-3.0000" Y="6.0000">
            <EasingData Type="0" />
          </PointFrame>
        </Timeline>
        <Timeline ActionTag="2008842401" Property="Scale">
          <ScaleFrame FrameIndex="0" X="1.0000" Y="1.0000">
            <EasingData Type="0" />
          </ScaleFrame>
        </Timeline>
        <Timeline ActionTag="2008842401" Property="RotationSkew">
          <ScaleFrame FrameIndex="0" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </ScaleFrame>
        </Timeline>
      </Animation>
      <AnimationList>
        <AnimationInfo Name="wave" StartIndex="0" EndIndex="100">
          <RenderColor A="255" R="238" G="130" B="238" />
        </AnimationInfo>
      </AnimationList>
      <ObjectData Name="Node" Tag="7" ctype="GameNodeObjectData">
        <Size X="0.0000" Y="0.0000" />
        <Children>
          <AbstractNodeData Name="hand" ActionTag="-1539082776" Tag="14" RotationSkewX="-8.3348" RotationSkewY="-8.3485" IconVisible="False" LeftMargin="-81.1703" RightMargin="-260.8297" TopMargin="-437.7921" BottomMargin="-83.2079" Rotation="-8.3348" ctype="SpriteObjectData">
            <Size X="342.0000" Y="521.0000" />
            <AnchorPoint ScaleX="0.2555" ScaleY="0.3112" />
            <Position X="6.2107" Y="78.9273" />
            <Scale ScaleX="0.1200" ScaleY="0.1200" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FileData Type="MarkedSubImage" Path="spritesheets/inGameUi/quest/hand2.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
            <BlendFunc Src="1" Dst="771" />
          </AbstractNodeData>
          <AbstractNodeData Name="feathermanbody" ActionTag="1422225661" Tag="15" IconVisible="False" LeftMargin="-318.5806" RightMargin="-319.4194" TopMargin="-805.1880" BottomMargin="-652.8120" ctype="SpriteObjectData">
            <Size X="638.0000" Y="1458.0000" />
            <Children>
              <AbstractNodeData Name="eye" ActionTag="703047519" Tag="16" RotationSkewX="-6.0000" RotationSkewY="-6.0000" IconVisible="False" LeftMargin="162.1833" RightMargin="220.8167" TopMargin="483.7411" BottomMargin="863.2589" Rotation="-6.0000" ctype="SpriteObjectData">
                <Size X="255.0000" Y="111.0000" />
                <AnchorPoint ScaleX="0.4939" ScaleY="0.2744" />
                <Position X="288.1278" Y="893.7173" />
                <Scale ScaleX="0.1200" ScaleY="0.1146" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.4516" Y="0.6130" />
                <PreSize X="0.0000" Y="0.0000" />
                <FileData Type="MarkedSubImage" Path="spritesheets/inGameUi/quest/eye.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <BlendFunc Src="1" Dst="771" />
              </AbstractNodeData>
            </Children>
            <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
            <Position X="0.4194" Y="76.1880" />
            <Scale ScaleX="0.1200" ScaleY="0.1200" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FileData Type="MarkedSubImage" Path="spritesheets/inGameUi/quest/feathmanbody.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
            <BlendFunc Src="1" Dst="771" />
          </AbstractNodeData>
          <AbstractNodeData Name="sprinkle" ActionTag="2008842401" Tag="45" IconVisible="True" LeftMargin="-3.0000" RightMargin="3.0000" TopMargin="-6.0000" BottomMargin="6.0000" ctype="ParticleObjectData">
            <Size X="0.0000" Y="0.0000" />
            <AnchorPoint />
            <Position X="-3.0000" Y="6.0000" />
            <Scale ScaleX="1.0000" ScaleY="1.0000" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FileData Type="Normal" Path="particles/particle_wetlandeffect1.plist" Plist="" />
            <BlendFunc Src="770" Dst="1" />
          </AbstractNodeData>
        </Children>
      </ObjectData>
    </Content>
  </Content>
</GameProjectFile>