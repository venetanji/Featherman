<GameProjectFile>
  <PropertyGroup Type="Node" Name="revive" ID="d4a0bb07-a601-4817-af44-6a581fc523e5" Version="2.3.2.3" />
  <Content ctype="GameProjectContent">
    <Content>
      <Animation Duration="15" Speed="1.0000" ActivedAnimationName="open">
        <Timeline ActionTag="160157976" Property="Position">
          <PointFrame FrameIndex="0" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </PointFrame>
          <PointFrame FrameIndex="15" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </PointFrame>
        </Timeline>
        <Timeline ActionTag="160157976" Property="Scale">
          <ScaleFrame FrameIndex="0" X="0.0100" Y="0.0100">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="15" X="1.0000" Y="1.0000">
            <EasingData Type="0" />
          </ScaleFrame>
        </Timeline>
        <Timeline ActionTag="160157976" Property="RotationSkew">
          <ScaleFrame FrameIndex="0" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="15" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </ScaleFrame>
        </Timeline>
      </Animation>
      <AnimationList>
        <AnimationInfo Name="open" StartIndex="0" EndIndex="15">
          <RenderColor A="255" R="220" G="20" B="60" />
        </AnimationInfo>
      </AnimationList>
      <ObjectData Name="Node" Tag="54" ctype="GameNodeObjectData">
        <Size X="0.0000" Y="0.0000" />
        <Children>
          <AbstractNodeData Name="revive" ActionTag="160157976" Tag="55" IconVisible="False" LeftMargin="-257.0000" RightMargin="-257.0000" TopMargin="-199.0000" BottomMargin="-199.0000" ctype="SpriteObjectData">
            <Size X="514.0000" Y="398.0000" />
            <Children>
              <AbstractNodeData Name="pay feather" ActionTag="629349412" Tag="56" IconVisible="False" LeftMargin="247.6025" RightMargin="111.3975" TopMargin="219.5915" BottomMargin="74.4085" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="11" BottomEage="11" Scale9OriginX="15" Scale9OriginY="11" Scale9Width="125" Scale9Height="82" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
                <Size X="155.0000" Y="104.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="325.1025" Y="126.4085" />
                <Scale ScaleX="1.2330" ScaleY="1.2330" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.6325" Y="0.3176" />
                <PreSize X="0.3016" Y="0.2613" />
                <TextColor A="255" R="65" G="65" B="70" />
                <DisabledFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/usefeather-button3-12.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <PressedFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/usefeather-button2-12.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <NormalFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/use feather-button-12.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
              <AbstractNodeData Name="home" ActionTag="-1047895043" Tag="21" IconVisible="False" LeftMargin="91.1397" RightMargin="316.8603" TopMargin="219.5915" BottomMargin="74.4085" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="11" BottomEage="11" Scale9OriginX="15" Scale9OriginY="11" Scale9Width="76" Scale9Height="82" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
                <Size X="106.0000" Y="104.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="144.1397" Y="126.4085" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.2804" Y="0.3176" />
                <PreSize X="0.2062" Y="0.2613" />
                <TextColor A="255" R="65" G="65" B="70" />
                <DisabledFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/home-button3.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <PressedFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/home-button2-12.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <NormalFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/home-button-12.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
            </Children>
            <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
            <Position />
            <Scale ScaleX="1.0000" ScaleY="1.0000" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FileData Type="MarkedSubImage" Path="spritesheets/inGameUi/dialogues/revive-12.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
            <BlendFunc Src="1" Dst="771" />
          </AbstractNodeData>
        </Children>
      </ObjectData>
    </Content>
  </Content>
</GameProjectFile>