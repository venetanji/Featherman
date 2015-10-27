<GameProjectFile>
  <PropertyGroup Type="Node" Name="feather_store" ID="b0cb54fc-ac15-43dc-8fed-20787d504c7b" Version="2.3.2.3" />
  <Content ctype="GameProjectContent">
    <Content>
      <Animation Duration="112" Speed="1.0000">
        <Timeline ActionTag="-986823028" Property="Scale">
          <ScaleFrame FrameIndex="15" X="1.0475" Y="1.0000">
            <EasingData Type="2" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="22" X="1.0000" Y="0.3000">
            <EasingData Type="1" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="27" X="1.0475" Y="1.0000">
            <EasingData Type="2" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="75" X="1.0475" Y="1.0000">
            <EasingData Type="2" />
          </ScaleFrame>
        </Timeline>
        <Timeline ActionTag="-986823028" Property="RotationSkew">
          <ScaleFrame FrameIndex="15" X="-6.0000" Y="-6.0000">
            <EasingData Type="0" />
          </ScaleFrame>
        </Timeline>
        <Timeline ActionTag="-986823028" Property="FileData">
          <TextureFrame FrameIndex="15" Tween="False">
            <TextureFile Type="MarkedSubImage" Path="spritesheets/inGameUi/quest/eye.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
          </TextureFrame>
        </Timeline>
        <Timeline ActionTag="1329954470" Property="RotationSkew">
          <ScaleFrame FrameIndex="52" X="-8.3348" Y="-8.3485">
            <EasingData Type="2" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="67" X="-2.6198" Y="-2.6354">
            <EasingData Type="2" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="82" X="-8.3348" Y="-8.3485">
            <EasingData Type="2" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="97" X="-2.6198" Y="-2.6354">
            <EasingData Type="2" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="112" X="-8.3348" Y="-8.3485">
            <EasingData Type="2" />
          </ScaleFrame>
        </Timeline>
        <Timeline ActionTag="-1315813219" Property="Position">
          <PointFrame FrameIndex="0" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </PointFrame>
          <PointFrame FrameIndex="15" X="49.0332" Y="-0.7335">
            <EasingData Type="0" />
          </PointFrame>
        </Timeline>
        <Timeline ActionTag="-1315813219" Property="Scale">
          <ScaleFrame FrameIndex="0" X="0.0100" Y="0.0100">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="15" X="1.0000" Y="1.0000">
            <EasingData Type="0" />
          </ScaleFrame>
        </Timeline>
        <Timeline ActionTag="-1315813219" Property="RotationSkew">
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
          <RenderColor A="255" R="250" G="128" B="114" />
        </AnimationInfo>
      </AnimationList>
      <ObjectData Name="Node" Tag="41" ctype="GameNodeObjectData">
        <Size X="0.0000" Y="0.0000" />
        <Children>
          <AbstractNodeData Name="store" ActionTag="-1315813219" Tag="42" IconVisible="False" LeftMargin="-244.4668" RightMargin="-342.5332" TopMargin="-206.2665" BottomMargin="-207.7335" ctype="SpriteObjectData">
            <Size X="587.0000" Y="414.0000" />
            <Children>
              <AbstractNodeData Name="feathermanbody" ActionTag="1333271152" Tag="44" IconVisible="False" LeftMargin="-306.8575" RightMargin="255.8575" TopMargin="-508.8667" BottomMargin="-535.1333" ctype="SpriteObjectData">
                <Size X="638.0000" Y="1458.0000" />
                <Children>
                  <AbstractNodeData Name="eye" ActionTag="-986823028" Tag="45" RotationSkewX="-6.0000" RotationSkewY="-6.0000" IconVisible="False" LeftMargin="162.1833" RightMargin="220.8167" TopMargin="483.7411" BottomMargin="863.2589" Rotation="-6.0000" ctype="SpriteObjectData">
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
                <Position X="12.1425" Y="193.8667" />
                <Scale ScaleX="0.3500" ScaleY="0.3500" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.0207" Y="0.4683" />
                <PreSize X="0.0000" Y="0.0000" />
                <FileData Type="MarkedSubImage" Path="spritesheets/inGameUi/quest/feathmanbody.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <BlendFunc Src="1" Dst="771" />
              </AbstractNodeData>
              <AbstractNodeData Name="hand" ActionTag="1329954470" Tag="43" RotationSkewX="-8.3348" RotationSkewY="-8.3485" IconVisible="False" LeftMargin="-69.4468" RightMargin="314.4468" TopMargin="-144.4719" BottomMargin="37.4719" Rotation="-8.3348" ctype="SpriteObjectData">
                <Size X="342.0000" Y="521.0000" />
                <AnchorPoint ScaleX="0.2555" ScaleY="0.3112" />
                <Position X="17.9342" Y="199.6071" />
                <Scale ScaleX="0.3000" ScaleY="0.3000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.0306" Y="0.4821" />
                <PreSize X="0.0000" Y="0.0000" />
                <FileData Type="MarkedSubImage" Path="spritesheets/inGameUi/quest/hand2.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <BlendFunc Src="1" Dst="771" />
              </AbstractNodeData>
              <AbstractNodeData Name="feather1" ActionTag="1384827690" Tag="48" IconVisible="False" LeftMargin="116.7657" RightMargin="365.2343" TopMargin="159.6979" BottomMargin="113.3021" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="11" BottomEage="11" Scale9OriginX="15" Scale9OriginY="11" Scale9Width="75" Scale9Height="119" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
                <Size X="105.0000" Y="141.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="169.2657" Y="183.8021" />
                <Scale ScaleX="1.0966" ScaleY="1.0966" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.2884" Y="0.4440" />
                <PreSize X="0.1789" Y="0.3406" />
                <TextColor A="255" R="65" G="65" B="70" />
                <DisabledFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/featherbuy1.2-button-18.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <PressedFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/featherbuy1.1-button-18.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <NormalFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/featherbuy1.0-button-18.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
              <AbstractNodeData Name="feather2" ActionTag="563038695" Tag="49" IconVisible="False" LeftMargin="258.8618" RightMargin="223.1382" TopMargin="159.6973" BottomMargin="113.3027" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="11" BottomEage="11" Scale9OriginX="15" Scale9OriginY="11" Scale9Width="75" Scale9Height="119" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
                <Size X="105.0000" Y="141.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="311.3618" Y="183.8027" />
                <Scale ScaleX="1.0966" ScaleY="1.0966" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.5304" Y="0.4440" />
                <PreSize X="0.1789" Y="0.3406" />
                <TextColor A="255" R="65" G="65" B="70" />
                <DisabledFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/featherbuy2.2-button-18.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <PressedFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/featherbuy2.1-button-18.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <NormalFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/featherbuy2.0-button-18.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
              <AbstractNodeData Name="feather3" ActionTag="1433960646" Tag="50" IconVisible="False" LeftMargin="397.7990" RightMargin="84.2010" TopMargin="159.4330" BottomMargin="113.5670" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="11" BottomEage="11" Scale9OriginX="15" Scale9OriginY="11" Scale9Width="75" Scale9Height="119" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
                <Size X="105.0000" Y="141.0000" />
                <AnchorPoint ScaleX="0.4027" ScaleY="0.5194" />
                <Position X="440.0825" Y="186.8024" />
                <Scale ScaleX="1.0966" ScaleY="1.0966" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.7497" Y="0.4512" />
                <PreSize X="0.1789" Y="0.3406" />
                <TextColor A="255" R="65" G="65" B="70" />
                <DisabledFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/featherbuy3.2-button-18.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <PressedFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/featherbuy3.1-button-18.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <NormalFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/featherbuy3.0-button-18.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
              <AbstractNodeData Name="price1" ActionTag="1592920611" Tag="32" IconVisible="False" LeftMargin="163.6658" RightMargin="373.3342" TopMargin="250.1137" BottomMargin="123.8863" IsCustomSize="True" FontSize="16" LabelText="x99&#xA;" HorizontalAlignmentType="HT_Center" VerticalAlignmentType="VT_Center" OutlineEnabled="True" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ShadowEnabled="True" ctype="TextObjectData">
                <Size X="50.0000" Y="40.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="188.6658" Y="143.8863" />
                <Scale ScaleX="1.0966" ScaleY="1.0966" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.3214" Y="0.3476" />
                <PreSize X="0.0000" Y="0.0000" />
                <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
                <OutlineColor A="255" R="0" G="0" B="0" />
                <ShadowColor A="255" R="0" G="0" B="0" />
              </AbstractNodeData>
              <AbstractNodeData Name="price2" ActionTag="-173271736" Tag="33" IconVisible="False" LeftMargin="307.1614" RightMargin="229.8386" TopMargin="250.1137" BottomMargin="123.8863" IsCustomSize="True" FontSize="16" LabelText="x9&#xA;" HorizontalAlignmentType="HT_Center" VerticalAlignmentType="VT_Center" OutlineEnabled="True" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ShadowEnabled="True" ctype="TextObjectData">
                <Size X="50.0000" Y="40.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="332.1614" Y="143.8863" />
                <Scale ScaleX="1.0966" ScaleY="1.0966" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.5659" Y="0.3476" />
                <PreSize X="0.0000" Y="0.0000" />
                <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
                <OutlineColor A="255" R="0" G="0" B="0" />
                <ShadowColor A="255" R="0" G="0" B="0" />
              </AbstractNodeData>
              <AbstractNodeData Name="price3" ActionTag="132958034" Tag="34" IconVisible="False" LeftMargin="448.4643" RightMargin="88.5357" TopMargin="250.1137" BottomMargin="123.8863" IsCustomSize="True" FontSize="16" LabelText="x9&#xA;" HorizontalAlignmentType="HT_Center" VerticalAlignmentType="VT_Center" OutlineEnabled="True" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ShadowEnabled="True" ctype="TextObjectData">
                <Size X="50.0000" Y="40.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="473.4643" Y="143.8863" />
                <Scale ScaleX="1.0966" ScaleY="1.0966" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.8066" Y="0.3476" />
                <PreSize X="0.0000" Y="0.0000" />
                <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
                <OutlineColor A="255" R="0" G="0" B="0" />
                <ShadowColor A="255" R="0" G="0" B="0" />
              </AbstractNodeData>
              <AbstractNodeData Name="close" ActionTag="-262317929" Tag="156" IconVisible="False" LeftMargin="482.0464" RightMargin="37.9536" TopMargin="15.9092" BottomMargin="330.0908" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="11" BottomEage="11" Scale9OriginX="15" Scale9OriginY="11" Scale9Width="37" Scale9Height="46" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
                <Size X="67.0000" Y="68.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="515.5464" Y="364.0908" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.8783" Y="0.8794" />
                <PreSize X="0.1141" Y="0.1643" />
                <TextColor A="255" R="65" G="65" B="70" />
                <DisabledFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/lobbysetting-close3-22.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <PressedFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/lobbysetting-close2-22.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <NormalFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/lobbysetting-close1-22.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
            </Children>
            <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
            <Position X="49.0332" Y="-0.7335" />
            <Scale ScaleX="1.0000" ScaleY="1.0000" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FileData Type="MarkedSubImage" Path="spritesheets/inGameUi/dialogues/store-1-12.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
            <BlendFunc Src="1" Dst="771" />
          </AbstractNodeData>
        </Children>
      </ObjectData>
    </Content>
  </Content>
</GameProjectFile>