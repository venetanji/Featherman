<GameProjectFile>
  <PropertyGroup Type="Node" Name="coinshop" ID="fe465e47-8e67-4344-9b99-e009497b190d" Version="2.3.2.3" />
  <Content ctype="GameProjectContent">
    <Content>
      <Animation Duration="120" Speed="1.0000">
        <Timeline ActionTag="-605409819" Property="Position">
          <PointFrame FrameIndex="0" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </PointFrame>
          <PointFrame FrameIndex="15" X="0.0000" Y="2.0000">
            <EasingData Type="0" />
          </PointFrame>
          <PointFrame FrameIndex="120" X="0.0000" Y="2.0000">
            <EasingData Type="0" />
          </PointFrame>
        </Timeline>
        <Timeline ActionTag="-605409819" Property="Scale">
          <ScaleFrame FrameIndex="0" X="0.0001" Y="0.0001">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="15" X="1.0000" Y="1.0000">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="120" X="1.0000" Y="1.0000">
            <EasingData Type="0" />
          </ScaleFrame>
        </Timeline>
        <Timeline ActionTag="-605409819" Property="RotationSkew">
          <ScaleFrame FrameIndex="0" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="15" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="120" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </ScaleFrame>
        </Timeline>
      </Animation>
      <AnimationList>
        <AnimationInfo Name="open" StartIndex="0" EndIndex="15">
          <RenderColor A="255" R="184" G="134" B="11" />
        </AnimationInfo>
      </AnimationList>
      <ObjectData Name="Node" Tag="82" ctype="GameNodeObjectData">
        <Size X="0.0000" Y="0.0000" />
        <Children>
          <AbstractNodeData Name="coin-shop" ActionTag="-605409819" Tag="83" IconVisible="False" LeftMargin="-269.5000" RightMargin="-269.5000" TopMargin="-310.0000" BottomMargin="-310.0000" ctype="SpriteObjectData">
            <Size X="539.0000" Y="620.0000" />
            <Children>
              <AbstractNodeData Name="coin_package1" ActionTag="30019285" UserData="coin_package1" Tag="83" IconVisible="False" LeftMargin="82.0000" RightMargin="65.0000" TopMargin="157.9133" BottomMargin="359.0867" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="11" BottomEage="11" Scale9OriginX="15" Scale9OriginY="11" Scale9Width="362" Scale9Height="81" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
                <Size X="392.0000" Y="103.0000" />
                <Children>
                  <AbstractNodeData Name="title" ActionTag="-1559220076" Tag="94" IconVisible="False" LeftMargin="303.5293" RightMargin="57.4707" TopMargin="30.8704" BottomMargin="45.1296" FontSize="24" LabelText="10" HorizontalAlignmentType="HT_Right" VerticalAlignmentType="VT_Center" OutlineEnabled="True" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ShadowEnabled="True" ctype="TextObjectData">
                    <Size X="31.0000" Y="27.0000" />
                    <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                    <Position X="319.0293" Y="58.6296" />
                    <Scale ScaleX="1.0000" ScaleY="1.0000" />
                    <CColor A="255" R="255" G="199" B="79" />
                    <PrePosition X="0.8139" Y="0.5692" />
                    <PreSize X="0.0000" Y="0.0000" />
                    <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
                    <OutlineColor A="255" R="0" G="0" B="0" />
                    <ShadowColor A="255" R="110" G="110" B="110" />
                  </AbstractNodeData>
                  <AbstractNodeData Name="price" ActionTag="768873341" Tag="95" IconVisible="False" LeftMargin="248.5304" RightMargin="57.4696" TopMargin="63.4598" BottomMargin="22.5402" FontSize="14" LabelText="HKD$ 8.00" HorizontalAlignmentType="HT_Right" VerticalAlignmentType="VT_Center" OutlineEnabled="True" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ShadowEnabled="True" ctype="TextObjectData">
                    <Size X="86.0000" Y="17.0000" />
                    <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                    <Position X="291.5304" Y="31.0402" />
                    <Scale ScaleX="1.0000" ScaleY="1.0000" />
                    <CColor A="255" R="255" G="255" B="255" />
                    <PrePosition X="0.7437" Y="0.3014" />
                    <PreSize X="0.0000" Y="0.0000" />
                    <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
                    <OutlineColor A="255" R="0" G="0" B="0" />
                    <ShadowColor A="255" R="110" G="110" B="110" />
                  </AbstractNodeData>
                </Children>
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="278.0000" Y="410.5867" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.5158" Y="0.6622" />
                <PreSize X="0.7273" Y="0.1661" />
                <TextColor A="255" R="65" G="65" B="70" />
                <DisabledFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/purchase button1.3-17.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <PressedFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/purchase button1.2-17.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <NormalFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/purchase button1.1-17.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
              <AbstractNodeData Name="coin_package2" ActionTag="-1069532468" UserData="coin_package2" Tag="84" IconVisible="False" LeftMargin="72.0000" RightMargin="55.0000" TopMargin="277.4133" BottomMargin="242.5867" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="11" BottomEage="11" Scale9OriginX="15" Scale9OriginY="11" Scale9Width="382" Scale9Height="78" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
                <Size X="412.0000" Y="100.0000" />
                <Children>
                  <AbstractNodeData Name="title" ActionTag="856366616" Tag="83" IconVisible="False" LeftMargin="297.5309" RightMargin="67.4691" TopMargin="23.6816" BottomMargin="49.3184" FontSize="24" LabelText="100" HorizontalAlignmentType="HT_Right" VerticalAlignmentType="VT_Center" OutlineEnabled="True" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ShadowEnabled="True" ctype="TextObjectData">
                    <Size X="47.0000" Y="27.0000" />
                    <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                    <Position X="321.0309" Y="62.8184" />
                    <Scale ScaleX="1.0000" ScaleY="1.0000" />
                    <CColor A="255" R="255" G="199" B="79" />
                    <PrePosition X="0.7792" Y="0.6282" />
                    <PreSize X="0.0000" Y="0.0000" />
                    <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
                    <OutlineColor A="255" R="0" G="0" B="0" />
                    <ShadowColor A="255" R="110" G="110" B="110" />
                  </AbstractNodeData>
                  <AbstractNodeData Name="price" ActionTag="1654430801" Tag="96" IconVisible="False" LeftMargin="249.5300" RightMargin="67.4700" TopMargin="58.5589" BottomMargin="24.4411" FontSize="14" LabelText="HKD$ 38.00&#xA;" HorizontalAlignmentType="HT_Right" VerticalAlignmentType="VT_Center" OutlineEnabled="True" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ShadowEnabled="True" ctype="TextObjectData">
                    <Size X="95.0000" Y="17.0000" />
                    <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                    <Position X="297.0300" Y="32.9411" />
                    <Scale ScaleX="1.0000" ScaleY="1.0000" />
                    <CColor A="255" R="255" G="255" B="255" />
                    <PrePosition X="0.7209" Y="0.3294" />
                    <PreSize X="0.0000" Y="0.0000" />
                    <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
                    <OutlineColor A="255" R="0" G="0" B="0" />
                    <ShadowColor A="255" R="110" G="110" B="110" />
                  </AbstractNodeData>
                </Children>
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="278.0000" Y="292.5867" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.5158" Y="0.4719" />
                <PreSize X="0.7644" Y="0.1613" />
                <TextColor A="255" R="65" G="65" B="70" />
                <DisabledFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/purchase button2.3-18.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <PressedFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/purchase button2.2-18.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <NormalFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/purchase button2.1-18.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
              <AbstractNodeData Name="coin_package3" ActionTag="-46490223" UserData="coin_package3" Tag="85" IconVisible="False" LeftMargin="70.0000" RightMargin="53.0000" TopMargin="386.4133" BottomMargin="125.5867" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="11" BottomEage="11" Scale9OriginX="15" Scale9OriginY="11" Scale9Width="386" Scale9Height="86" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
                <Size X="416.0000" Y="108.0000" />
                <Children>
                  <AbstractNodeData Name="title" ActionTag="-770902859" Tag="91" IconVisible="False" LeftMargin="236.5292" RightMargin="69.4708" TopMargin="60.4998" BottomMargin="30.5002" FontSize="14" LabelText="HKD$ 168.00" HorizontalAlignmentType="HT_Right" VerticalAlignmentType="VT_Center" OutlineEnabled="True" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ShadowEnabled="True" ctype="TextObjectData">
                    <Size X="105.0000" Y="17.0000" />
                    <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                    <Position X="291.5292" Y="39.0002" />
                    <Scale ScaleX="1.0000" ScaleY="1.0000" />
                    <CColor A="255" R="255" G="255" B="255" />
                    <PrePosition X="0.7008" Y="0.3611" />
                    <PreSize X="0.0000" Y="0.0000" />
                    <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
                    <OutlineColor A="255" R="0" G="0" B="0" />
                    <ShadowColor A="255" R="110" G="110" B="110" />
                  </AbstractNodeData>
                  <AbstractNodeData Name="price" ActionTag="-1052867386" Tag="92" IconVisible="False" LeftMargin="277.5282" RightMargin="69.4718" TopMargin="27.0852" BottomMargin="53.9148" FontSize="24" LabelText="1,000" HorizontalAlignmentType="HT_Right" VerticalAlignmentType="VT_Center" OutlineEnabled="True" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ShadowEnabled="True" ctype="TextObjectData">
                    <Size X="69.0000" Y="27.0000" />
                    <AnchorPoint ScaleX="0.4048" ScaleY="0.8124" />
                    <Position X="305.4594" Y="75.8496" />
                    <Scale ScaleX="1.0000" ScaleY="1.0000" />
                    <CColor A="255" R="255" G="199" B="79" />
                    <PrePosition X="0.7343" Y="0.7023" />
                    <PreSize X="0.0000" Y="0.0000" />
                    <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
                    <OutlineColor A="255" R="0" G="0" B="0" />
                    <ShadowColor A="255" R="110" G="110" B="110" />
                  </AbstractNodeData>
                </Children>
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="278.0000" Y="179.5867" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.5158" Y="0.2897" />
                <PreSize X="0.7718" Y="0.1742" />
                <TextColor A="255" R="65" G="65" B="70" />
                <DisabledFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/purchase button3.3-19.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <PressedFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/purchase button3.2-19.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <NormalFileData Type="MarkedSubImage" Path="spritesheets/inGameUi/buttons/purchase button3.1-19.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
              <AbstractNodeData Name="20%" ActionTag="475927547" Tag="85" IconVisible="False" LeftMargin="83.0000" RightMargin="81.0000" TopMargin="503.8528" BottomMargin="59.1472" FontSize="16" LabelText="*20% will be donated to WWF &#xA;HONG KONG to help with Black-Faced &#xA;Spoonbill conservation." HorizontalAlignmentType="HT_Center" OutlineEnabled="True" ShadowOffsetX="1.0000" ShadowOffsetY="-1.0000" ShadowEnabled="True" ctype="TextObjectData">
                <Size X="374.0000" Y="57.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="270.0000" Y="87.6472" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.5019" Y="0.1414" />
                <PreSize X="0.0000" Y="0.0000" />
                <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
                <OutlineColor A="255" R="0" G="0" B="0" />
                <ShadowColor A="255" R="0" G="0" B="0" />
              </AbstractNodeData>
              <AbstractNodeData Name="close" ActionTag="2082935512" Tag="84" IconVisible="False" LeftMargin="453.0000" RightMargin="17.0000" TopMargin="94.1921" BottomMargin="456.8079" TouchEnable="True" FontSize="14" Scale9Enable="True" LeftEage="15" RightEage="15" TopEage="11" BottomEage="11" Scale9OriginX="15" Scale9OriginY="11" Scale9Width="37" Scale9Height="46" ShadowOffsetX="2.0000" ShadowOffsetY="-2.0000" ctype="ButtonObjectData">
                <Size X="68.0000" Y="69.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5447" />
                <Position X="487.0000" Y="494.3922" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.9052" Y="0.7974" />
                <PreSize X="0.1264" Y="0.1113" />
                <TextColor A="255" R="65" G="65" B="70" />
                <DisabledFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/close-button1-14.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <PressedFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/close-button2-14.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <NormalFileData Type="MarkedSubImage" Path="spritesheets/nonGameUi/lobby/close-button1-14.png" Plist="spritesheets/nonGameUi/nonGameUi.plist" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
            </Children>
            <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
            <Position />
            <Scale ScaleX="0.0001" ScaleY="0.0001" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition />
            <PreSize X="0.0000" Y="0.0000" />
            <FileData Type="MarkedSubImage" Path="spritesheets/inGameUi/dialogues/coinshop-1-13.png" Plist="spritesheets/inGameUi/inGameUi.plist" />
            <BlendFunc Src="1" Dst="771" />
          </AbstractNodeData>
        </Children>
      </ObjectData>
    </Content>
  </Content>
</GameProjectFile>