<GameProjectFile>
  <PropertyGroup Type="Scene" Name="world" ID="b9d12665-8403-49eb-aee1-e7380584b612" Version="2.3.2.3" />
  <Content ctype="GameProjectContent">
    <Content>
      <Animation Duration="71" Speed="1.0000">
        <Timeline ActionTag="1660440079" Property="Position">
          <PointFrame FrameIndex="0" X="-719.9999" Y="767.9999">
            <EasingData Type="0" />
          </PointFrame>
          <PointFrame FrameIndex="35" X="400.0000" Y="767.9999">
            <EasingData Type="0" />
          </PointFrame>
          <PointFrame FrameIndex="45" X="400.0000" Y="767.9999">
            <EasingData Type="0" />
          </PointFrame>
          <PointFrame FrameIndex="70" X="1440.0000" Y="767.9999">
            <EasingData Type="0" />
          </PointFrame>
        </Timeline>
        <Timeline ActionTag="1660440079" Property="Scale">
          <ScaleFrame FrameIndex="0" X="1.0000" Y="1.0000">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="35" X="1.0000" Y="1.0000">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="45" X="1.0000" Y="1.0000">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="70" X="1.0000" Y="1.0000">
            <EasingData Type="0" />
          </ScaleFrame>
        </Timeline>
        <Timeline ActionTag="1660440079" Property="RotationSkew">
          <ScaleFrame FrameIndex="0" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="35" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="45" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </ScaleFrame>
          <ScaleFrame FrameIndex="70" X="0.0000" Y="0.0000">
            <EasingData Type="0" />
          </ScaleFrame>
        </Timeline>
        <Timeline ActionTag="1660440079" Property="FrameEvent">
          <EventFrame FrameIndex="71" Tween="False" Value="" />
        </Timeline>
      </Animation>
      <AnimationList>
        <AnimationInfo Name="gameOver" StartIndex="10" EndIndex="70">
          <RenderColor A="255" R="186" G="85" B="211" />
        </AnimationInfo>
      </AnimationList>
      <ObjectData Name="Scene" Tag="25" ctype="GameNodeObjectData">
        <Size X="800.0000" Y="1280.0000" />
        <Children>
          <AbstractNodeData Name="gameOver" ActionTag="1660440079" Tag="43" IconVisible="False" PositionPercentXEnabled="True" PositionPercentYEnabled="True" HorizontalEdge="BothEdge" VerticalEdge="BothEdge" LeftMargin="-879.4999" RightMargin="1360.4999" TopMargin="486.5001" BottomMargin="742.4999" FontSize="48" LabelText="Game Over" OutlineSize="0" ShadowOffsetX="0.0000" ShadowOffsetY="0.0000" ctype="TextObjectData">
            <Size X="319.0000" Y="51.0000" />
            <Children>
              <AbstractNodeData Name="scoreText" ActionTag="806451042" Tag="14" IconVisible="False" PositionPercentXEnabled="True" HorizontalEdge="BothEdge" LeftMargin="31.0000" RightMargin="31.0000" TopMargin="174.9997" BottomMargin="-161.9997" FontSize="36" LabelText="Your score:&#xA;" HorizontalAlignmentType="HT_Center" VerticalAlignmentType="VT_Center" OutlineSize="0" ShadowOffsetX="0.0000" ShadowOffsetY="0.0000" ctype="TextObjectData">
                <Size X="257.0000" Y="38.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="159.5000" Y="-142.9997" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.5000" Y="-2.8039" />
                <PreSize X="1.0564" Y="1.0392" />
                <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
              <AbstractNodeData Name="scoreNumber" ActionTag="-559159765" Tag="15" IconVisible="False" PositionPercentXEnabled="True" HorizontalEdge="BothEdge" LeftMargin="54.4994" RightMargin="54.5006" TopMargin="247.4995" BottomMargin="-249.4995" FontSize="50" LabelText="999999&#xA;" HorizontalAlignmentType="HT_Center" VerticalAlignmentType="VT_Center" OutlineSize="0" ShadowOffsetX="0.0000" ShadowOffsetY="0.0000" ctype="TextObjectData">
                <Size X="210.0000" Y="53.0000" />
                <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
                <Position X="159.4994" Y="-222.9995" />
                <Scale ScaleX="1.0000" ScaleY="1.0000" />
                <CColor A="255" R="255" G="255" B="255" />
                <PrePosition X="0.5000" Y="-4.3725" />
                <PreSize X="1.0564" Y="1.0392" />
                <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
                <OutlineColor A="255" R="255" G="0" B="0" />
                <ShadowColor A="255" R="110" G="110" B="110" />
              </AbstractNodeData>
            </Children>
            <AnchorPoint ScaleX="0.5000" ScaleY="0.5000" />
            <Position X="-719.9999" Y="767.9999" />
            <Scale ScaleX="1.0000" ScaleY="1.0000" />
            <CColor A="255" R="255" G="255" B="255" />
            <PrePosition X="-0.9000" Y="0.6000" />
            <PreSize X="0.4431" Y="0.0398" />
            <FontResource Type="Normal" Path="fonts/Vanilla.ttf" Plist="" />
            <OutlineColor A="255" R="255" G="0" B="0" />
            <ShadowColor A="255" R="255" G="127" B="80" />
          </AbstractNodeData>
        </Children>
      </ObjectData>
    </Content>
  </Content>
</GameProjectFile>