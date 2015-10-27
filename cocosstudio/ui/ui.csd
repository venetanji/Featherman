<GameProjectFile>
  <PropertyGroup Type="Node" Name="ui" ID="3ddbbcbf-b0ab-465a-b768-8981902be525" Version="2.3.2.3" />
  <Content ctype="GameProjectContent">
    <Content>
      <Animation Duration="0" Speed="1.0000" />
      <ObjectData Name="Node" Tag="27" ctype="GameNodeObjectData">
        <Size X="0.0000" Y="0.0000" />
        <Children>
          <AbstractNodeData Name="staminaBar" ActionTag="554341850" Tag="21" IconVisible="False" LeftMargin="320.0272" RightMargin="-520.0272" TopMargin="53.8489" BottomMargin="-67.8489" ProgressInfo="100" ctype="LoadingBarObjectData">
            <Size X="200.0000" Y="14.0000" />
            <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
            <Position X="420.0272" Y="-60.8489" />
            <Scale ScaleX="2.1911" ScaleY="2.6000" />
            <CColor A="255" R="252" G="238" B="33" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <ImageFileData Type="Default" Path="Default/LoadingBarFile.png" Plist="" />
          </AbstractNodeData>
          <AbstractNodeData Name="staminaUi" CanEdit="False" ActionTag="703658570" Tag="31" IconVisible="False" LeftMargin="191.3918" RightMargin="-642.3918" TopMargin="13.8206" BottomMargin="-91.8206" ctype="SpriteObjectData">
            <Size X="451.0000" Y="78.0000" />
            <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
            <Position X="416.8918" Y="-52.8206" />
            <Scale ScaleX="1.0000" ScaleY="1.0000" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FileData Type="MarkedSubImage" Path="spritesheets/inGameUi/hud/stamina-05.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
            <BlendFunc Src="1" Dst="771" />
          </AbstractNodeData>
          <AbstractNodeData Name="featherUi" ActionTag="2036269954" Tag="28" IconVisible="False" LeftMargin="183.6110" RightMargin="-372.6110" TopMargin="100.4107" BottomMargin="-165.4107" ctype="SpriteObjectData">
            <Size X="189.0000" Y="65.0000" />
            <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
            <Position X="278.1110" Y="-132.9107" />
            <Scale ScaleX="1.0000" ScaleY="1.0000" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FileData Type="MarkedSubImage" Path="spritesheets/inGameUi/hud/feather-05.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
            <BlendFunc Src="1" Dst="771" />
          </AbstractNodeData>
          <AbstractNodeData Name="flockUi" ActionTag="-321333028" Tag="27" IconVisible="False" LeftMargin="10.9379" RightMargin="-176.9379" TopMargin="24.1582" BottomMargin="-179.1582" ctype="SpriteObjectData">
            <Size X="166.0000" Y="155.0000" />
            <Children>
              <AbstractNodeData Name="flocksize" ActionTag="116715904" Tag="34" IconVisible="False" LeftMargin="52.9640" RightMargin="53.0360" TopMargin="120.2612" BottomMargin="7.7388" FontSize="22" LabelText="9999&#xA;" HorizontalAlignmentType="HT_Center" VerticalAlignmentType="VT_Center" OutlineSize="2" OutlineEnabled="True" ShadowOffsetX="-1.0000" ShadowOffsetY="-1.0000" ShadowEnabled="True" ctype="TextObjectData">
                <Size X="60.0000" Y="27.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="82.9640" Y="21.2388" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.4998" Y="0.1370" />
                <PreSize X="0.0000" Y="0.0000" />
                <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
                <OutlineColor A="255" R="51" G="51" B="51" />
                <ShadowColor A="255" R="51" G="51" B="51" />
              </AbstractNodeData>
              <AbstractNodeData Name="level" ActionTag="1332823643" Tag="13" IconVisible="False" LeftMargin="40.9640" RightMargin="37.0360" TopMargin="66.2612" BottomMargin="67.7388" FontSize="18" LabelText="LEVEL 1" HorizontalAlignmentType="HT_Center" VerticalAlignmentType="VT_Center" OutlineEnabled="True" ShadowOffsetX="-1.0000" ShadowOffsetY="-1.0000" ShadowEnabled="True" ctype="TextObjectData">
                <Size X="88.0000" Y="21.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="84.9640" Y="78.2388" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.5118" Y="0.5048" />
                <PreSize X="0.0000" Y="0.0000" />
                <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
                <OutlineColor A="255" R="51" G="51" B="51" />
                <ShadowColor A="255" R="51" G="51" B="51" />
              </AbstractNodeData>
            </Children>
            <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
            <Position X="93.9379" Y="-101.6582" />
            <Scale ScaleX="1.0000" ScaleY="1.0000" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FileData Type="MarkedSubImage" Path="spritesheets/inGameUi/hud/flocksize.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
            <BlendFunc Src="1" Dst="771" />
          </AbstractNodeData>
          <AbstractNodeData Name="coinUi" ActionTag="-1751727390" Tag="32" IconVisible="False" LeftMargin="431.8939" RightMargin="-620.8939" TopMargin="96.8425" BottomMargin="-161.8425" ctype="SpriteObjectData">
            <Size X="189.0000" Y="65.0000" />
            <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
            <Position X="526.3939" Y="-129.3425" />
            <Scale ScaleX="1.0000" ScaleY="1.0000" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FileData Type="MarkedSubImage" Path="spritesheets/inGameUi/hud/coin-05.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
            <BlendFunc Src="1" Dst="771" />
          </AbstractNodeData>
          <AbstractNodeData Name="addCoins" ActionTag="-1877824559" VisibleForFrame="False" Tag="33" IconVisible="False" LeftMargin="548.0666" RightMargin="-598.0666" TopMargin="109.2062" BottomMargin="-159.2062" ctype="SpriteObjectData">
            <Size X="50.0000" Y="50.0000" />
            <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
            <Position X="573.0666" Y="-134.2062" />
            <Scale ScaleX="1.0000" ScaleY="1.0000" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FileData Type="MarkedSubImage" Path="spritesheets/inGameUi/hud/plus-06.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
            <BlendFunc Src="1" Dst="771" />
          </AbstractNodeData>
          <AbstractNodeData Name="coinCount" ActionTag="-1554781627" Tag="23" IconVisible="False" LeftMargin="515.4963" RightMargin="-562.4963" TopMargin="122.5352" BottomMargin="-147.5352" FontSize="24" LabelText="999" HorizontalAlignmentType="HT_Right" VerticalAlignmentType="VT_Center" OutlineEnabled="True" ShadowOffsetX="-1.0000" ShadowOffsetY="-1.0000" ShadowEnabled="True" ctype="TextObjectData">
            <Size X="52.0000" Y="27.0000" />
            <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
            <Position X="538.9963" Y="-135.0352" />
            <Scale ScaleX="1.0000" ScaleY="1.0000" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
            <OutlineColor A="255" R="51" G="51" B="51" />
            <ShadowColor A="255" R="51" G="51" B="51" />
          </AbstractNodeData>
          <AbstractNodeData Name="featherCount" ActionTag="-1300483394" Tag="22" IconVisible="False" LeftMargin="280.1750" RightMargin="-327.1750" TopMargin="121.2059" BottomMargin="-146.2059" FontSize="24" LabelText="999" HorizontalAlignmentType="HT_Right" VerticalAlignmentType="VT_Center" OutlineEnabled="True" ShadowOffsetX="-1.0000" ShadowOffsetY="-1.0000" ShadowEnabled="True" ctype="TextObjectData">
            <Size X="52.0000" Y="27.0000" />
            <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
            <Position X="303.6750" Y="-133.7059" />
            <Scale ScaleX="1.0000" ScaleY="1.0000" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
            <OutlineColor A="255" R="51" G="51" B="51" />
            <ShadowColor A="255" R="51" G="51" B="51" />
          </AbstractNodeData>
          <AbstractNodeData Name="flaps" ActionTag="816827831" Tag="64" IconVisible="False" LeftMargin="84.2836" RightMargin="-484.2836" TopMargin="300.3848" BottomMargin="-342.3848" IsCustomSize="True" FontSize="36" LabelText="Flaps:" VerticalAlignmentType="VT_Center" OutlineSize="2" OutlineEnabled="True" ShadowOffsetX="-1.0000" ShadowOffsetY="-1.0000" ShadowEnabled="True" ctype="TextObjectData">
            <Size X="400.0000" Y="42.0000" />
            <AnchorPoint ScaleX="-0.0514" ScaleY="-0.4788" />
            <Position X="63.7236" Y="-362.4944" />
            <Scale ScaleX="1.0000" ScaleY="1.0000" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
            <OutlineColor A="255" R="51" G="51" B="51" />
            <ShadowColor A="255" R="51" G="51" B="51" />
          </AbstractNodeData>
          <AbstractNodeData Name="purchase" ActionTag="352156545" Tag="30" IconVisible="False" LeftMargin="588.8334" RightMargin="-638.8334" TopMargin="111.6733" BottomMargin="-161.6733" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="11" BottomEage="11" Scale9OriginX="15" Scale9OriginY="11" Scale9Width="20" Scale9Height="28" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
            <Size X="50.0000" Y="50.0000" />
            <AnchorPoint ScaleX="0.5133" ScaleY="0.4800" />
            <Position X="614.5000" Y="-137.6733" />
            <Scale ScaleX="1.2000" ScaleY="1.2000" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <TextColor A="255" R="65" G="65" B="70" />
            <DisabledFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/hud/purchase-button3-14.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
            <PressedFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/hud/purchase-button2-14.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
            <NormalFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/hud/purchase-button1-14.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
            <OutlineColor A="255" R="255" G="0" B="0" />
            <ShadowColor A="255" R="110" G="110" B="110" />
          </AbstractNodeData>
        </Children>
      </ObjectData>
    </Content>
  </Content>
</GameProjectFile>