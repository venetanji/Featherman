<GameProjectFile>
  <PropertyGroup Type="Node" Name="featherman_quest" ID="cf454dcb-2461-4980-b253-6df0c4be3c6a" Version="2.3.2.3" />
  <Content ctype="GameProjectContent">
    <Content>
      <Animation Duration="100" Speed="1.0000" ActivedAnimationName="wave">
        <Timeline ActionTag="1712516213" Property="FileData">
          <TextureFrame FrameIndex="39" Tween="False">
            <TextureFile Type="MarkedSubImage" Path="spritesheets/inGameUi/quest/quest-01.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
          </TextureFrame>
          <TextureFrame FrameIndex="67" Tween="False">
            <TextureFile Type="MarkedSubImage" Path="spritesheets/inGameUi/quest/quest-01.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
          </TextureFrame>
        </Timeline>
        <Timeline ActionTag="-479647700" Property="RotationSkew">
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
        <Timeline ActionTag="-162510547" Property="Scale">
          <ScaleFrame FrameIndex="0" X="1.0475" Y="1.0000">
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
        <Timeline ActionTag="-162510547" Property="RotationSkew">
          <ScaleFrame FrameIndex="0" X="-6.0000" Y="-6.0000">
            <EasingData Type="0" />
          </ScaleFrame>
        </Timeline>
        <Timeline ActionTag="-162510547" Property="FileData">
          <TextureFrame FrameIndex="0" Tween="False">
            <TextureFile Type="MarkedSubImage" Path="spritesheets/inGameUi/quest/eye.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
          </TextureFrame>
        </Timeline>
      </Animation>
      <AnimationList>
        <AnimationInfo Name="wave" StartIndex="0" EndIndex="100">
          <RenderColor A="255" R="245" G="245" B="220" />
        </AnimationInfo>
      </AnimationList>
      <ObjectData Name="Node" Tag="22" ctype="GameNodeObjectData">
        <Size X="0.0000" Y="0.0000" />
        <Children>
          <AbstractNodeData Name="quest" ActionTag="1712516213" Tag="23" IconVisible="False" LeftMargin="-245.3333" RightMargin="-367.6667" TopMargin="-978.8885" BottomMargin="548.8885" ctype="SpriteObjectData">
            <Size X="613.0000" Y="430.0000" />
            <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
            <Position X="61.1667" Y="763.8885" />
            <Scale ScaleX="1.0000" ScaleY="1.0000" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FileData Type="MarkedSubImage" Path="spritesheets/inGameUi/quest/quest-01.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
            <BlendFunc Src="1" Dst="771" />
          </AbstractNodeData>
          <AbstractNodeData Name="hand" ActionTag="-479647700" Tag="25" RotationSkewX="-8.3348" RotationSkewY="-8.3485" IconVisible="False" LeftMargin="-289.6837" RightMargin="-52.3163" TopMargin="-1028.6613" BottomMargin="507.6613" Rotation="-8.3348" ctype="SpriteObjectData">
            <Size X="342.0000" Y="521.0000" />
            <AnchorPoint ScaleX="0.2555" ScaleY="0.3112" />
            <Position X="-202.3027" Y="669.7965" />
            <Scale ScaleX="0.4500" ScaleY="0.4500" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FileData Type="MarkedSubImage" Path="spritesheets/inGameUi/quest/hand2.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
            <BlendFunc Src="1" Dst="771" />
          </AbstractNodeData>
          <AbstractNodeData Name="feathermanbody" ActionTag="2016720573" Tag="24" IconVisible="False" LeftMargin="-534.3713" RightMargin="-103.6287" TopMargin="-1372.3154" BottomMargin="-85.6846" ctype="SpriteObjectData">
            <Size X="638.0000" Y="1458.0000" />
            <Children>
              <AbstractNodeData Name="eye" ActionTag="-162510547" Tag="26" RotationSkewX="-6.0000" RotationSkewY="-6.0000" IconVisible="False" LeftMargin="162.1833" RightMargin="220.8167" TopMargin="483.7411" BottomMargin="863.2589" Rotation="-6.0000" ctype="SpriteObjectData">
                <Size X="255.0000" Y="111.0000" />
                <AnchorPoint ScaleX="0.4939" ScaleY="0.2744" />
                <Position X="288.1278" Y="893.7173" />
                <Scale ScaleX="1.0475" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.4516" Y="0.6130" />
                <PreSize X="0.0000" Y="0.0000" />
                <FileData Type="MarkedSubImage" Path="spritesheets/inGameUi/quest/eye.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <BlendFunc Src="1" Dst="771" />
              </AbstractNodeData>
            </Children>
            <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
            <Position X="-215.3713" Y="643.3154" />
            <Scale ScaleX="0.4500" ScaleY="0.4500" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FileData Type="MarkedSubImage" Path="spritesheets/inGameUi/quest/feathmanbody.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
            <BlendFunc Src="1" Dst="771" />
          </AbstractNodeData>
          <AbstractNodeData Name="message" ActionTag="-290265169" Tag="20" IconVisible="False" LeftMargin="-101.4648" RightMargin="-278.5352" TopMargin="-869.1333" BottomMargin="649.1333" IsCustomSize="True" FontSize="30" LabelText="Text Label" HorizontalAlignmentType="HT_Center" VerticalAlignmentType="VT_Center" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="TextObjectData">
            <Size X="380.0000" Y="220.0000" />
            <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
            <Position X="88.5352" Y="759.1333" />
            <Scale ScaleX="1.0000" ScaleY="1.0000" />
            <CColor A="255" R="0" G="0" B="0" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
            <OutlineColor A="255" R="255" G="0" B="0" />
            <ShadowColor A="255" R="110" G="110" B="110" />
          </AbstractNodeData>
        </Children>
      </ObjectData>
    </Content>
  </Content>
</GameProjectFile>