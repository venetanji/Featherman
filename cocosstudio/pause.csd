<GameProjectFile>
  <PropertyGroup Type="Node" Name="pause" ID="560a8f2d-f429-47c4-b226-c9125dff00b7" Version="2.3.2.3" />
  <Content ctype="GameProjectContent">
    <Content>
      <Animation Duration="15" Speed="1.0000" ActivedAnimationName="open">
        <Timeline ActionTag="-628211323" Property="Position">
          <PointFrame FrameIndex="0" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </PointFrame>
          <PointFrame FrameIndex="15" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </PointFrame>
        </Timeline>
        <Timeline ActionTag="-628211323" Property="Scale">
          <ScaleFrame FrameIndex="0" X="0.0100" Y="0.0100">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="15" X="1.0000" Y="1.0000">
            <EasingData Type="0" />
          </ScaleFrame>
        </Timeline>
        <Timeline ActionTag="-628211323" Property="RotationSkew">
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
          <RenderColor A="255" R="47" G="79" B="79" />
        </AnimationInfo>
      </AnimationList>
      <ObjectData Name="Node" Tag="58" ctype="GameNodeObjectData">
        <Size X="0.0000" Y="0.0000" />
        <Children>
          <AbstractNodeData Name="pause" ActionTag="-628211323" Tag="70" IconVisible="False" LeftMargin="-270.0000" RightMargin="-270.0000" TopMargin="-299.0000" BottomMargin="-299.0000" ctype="SpriteObjectData">
            <Size X="540.0000" Y="598.0000" />
            <Children>
              <AbstractNodeData Name="m-on" ActionTag="1079522468" Tag="21" IconVisible="False" LeftMargin="266.5220" RightMargin="221.4780" TopMargin="196.0433" BottomMargin="351.9567" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="11" BottomEage="11" Scale9OriginX="15" Scale9OriginY="11" Scale9Width="22" Scale9Height="28" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
                <Size X="52.0000" Y="50.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="292.5220" Y="376.9567" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.5417" Y="0.6304" />
                <PreSize X="0.0963" Y="0.0836" />
                <TextColor A="255" R="65" G="65" B="70" />
                <DisabledFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/on-button2-12.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <PressedFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/on-button1-12.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <NormalFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/on-button-12.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
              <AbstractNodeData Name="m-off" ActionTag="267245490" Tag="20" IconVisible="False" LeftMargin="364.3908" RightMargin="123.6092" TopMargin="196.0433" BottomMargin="351.9567" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="11" BottomEage="11" Scale9OriginX="15" Scale9OriginY="11" Scale9Width="22" Scale9Height="28" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
                <Size X="52.0000" Y="50.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="390.3908" Y="376.9567" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.7229" Y="0.6304" />
                <PreSize X="0.0963" Y="0.0836" />
                <TextColor A="255" R="65" G="65" B="70" />
                <DisabledFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/off-button2-12.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <PressedFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/off-button1-12.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <NormalFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/off-button-12.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
              <AbstractNodeData Name="play" ActionTag="-1285232717" Tag="71" IconVisible="False" PositionPercentXEnabled="True" HorizontalEdge="BothEdge" LeftMargin="358.8860" RightMargin="75.1140" TopMargin="403.0354" BottomMargin="90.9646" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="15" BottomEage="15" Scale9OriginX="15" Scale9OriginY="15" Scale9Width="76" Scale9Height="74" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
                <Size X="106.0000" Y="104.0000" />
                <AnchorPoint ScaleX="1.0000" />
                <Position X="464.8860" Y="90.9646" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.8609" Y="0.1521" />
                <PreSize X="0.1963" Y="0.1739" />
                <TextColor A="255" R="65" G="65" B="70" />
                <DisabledFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/play-button3-12.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <PressedFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/play-button2-12.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <NormalFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/play-button-12.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
              <AbstractNodeData Name="retry" ActionTag="2106802547" Tag="72" IconVisible="False" LeftMargin="219.3047" RightMargin="214.6953" TopMargin="403.0355" BottomMargin="90.9645" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="11" BottomEage="11" Scale9OriginX="15" Scale9OriginY="11" Scale9Width="76" Scale9Height="82" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
                <Size X="106.0000" Y="104.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="272.3047" Y="142.9645" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.5043" Y="0.2391" />
                <PreSize X="0.1963" Y="0.1739" />
                <TextColor A="255" R="65" G="65" B="70" />
                <DisabledFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/retry-button3-12.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <PressedFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/retry-button2-12.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <NormalFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/retry-button-12.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
              <AbstractNodeData Name="home" ActionTag="582010500" Tag="73" IconVisible="False" LeftMargin="76.3461" RightMargin="357.6539" TopMargin="403.0355" BottomMargin="90.9645" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="11" BottomEage="11" Scale9OriginX="15" Scale9OriginY="11" Scale9Width="76" Scale9Height="82" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
                <Size X="106.0000" Y="104.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="129.3461" Y="142.9645" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.2395" Y="0.2391" />
                <PreSize X="0.1963" Y="0.1739" />
                <TextColor A="255" R="65" G="65" B="70" />
                <DisabledFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/home-button3.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <PressedFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/home-button2-12.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <NormalFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/home-button-12.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
              <AbstractNodeData Name="s-on" ActionTag="-732869979" Tag="24" IconVisible="False" LeftMargin="267.3914" RightMargin="220.6086" TopMargin="268.4347" BottomMargin="279.5653" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="11" BottomEage="11" Scale9OriginX="15" Scale9OriginY="11" Scale9Width="22" Scale9Height="28" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
                <Size X="52.0000" Y="50.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="293.3914" Y="304.5653" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.5433" Y="0.5093" />
                <PreSize X="0.0963" Y="0.0836" />
                <TextColor A="255" R="65" G="65" B="70" />
                <DisabledFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/on-button2-12.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <PressedFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/on-button1-12.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <NormalFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/on-button-12.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
              <AbstractNodeData Name="s-off" ActionTag="497416979" Tag="25" IconVisible="False" LeftMargin="365.2602" RightMargin="122.7398" TopMargin="268.4347" BottomMargin="279.5653" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="11" BottomEage="11" Scale9OriginX="15" Scale9OriginY="11" Scale9Width="22" Scale9Height="28" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
                <Size X="52.0000" Y="50.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="391.2602" Y="304.5653" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.7246" Y="0.5093" />
                <PreSize X="0.0963" Y="0.0836" />
                <TextColor A="255" R="65" G="65" B="70" />
                <DisabledFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/off-button2-12.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <PressedFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/off-button1-12.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <NormalFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/off-button-12.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
            </Children>
            <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
            <Position />
            <Scale ScaleX="0.0100" ScaleY="0.0100" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/pause-1-12.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
            <BlendFunc Src="1" Dst="771" />
          </AbstractNodeData>
        </Children>
      </ObjectData>
    </Content>
  </Content>
</GameProjectFile>