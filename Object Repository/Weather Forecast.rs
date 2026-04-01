<?xml version="1.0" encoding="UTF-8"?>
<WebServiceRequestEntity>
   <description></description>
   <name>Weather Forecast</name>
   <tag></tag>
   <elementGuidId>27bdd029-b509-493a-88de-07691e4c7d4d</elementGuidId>
   <selectorMethod>BASIC</selectorMethod>
   <smartLocatorEnabled>false</smartLocatorEnabled>
   <useRalativeImagePath>false</useRalativeImagePath>
   <autoUpdateContent>true</autoUpdateContent>
   <connectionTimeout>0</connectionTimeout>
   <followRedirects>true</followRedirects>
   <httpBody></httpBody>
   <httpBodyContent></httpBodyContent>
   <httpBodyType></httpBodyType>
   <katalonVersion>10.1.1</katalonVersion>
   <maxResponseSize>0</maxResponseSize>
   <migratedVersion>5.4.1</migratedVersion>
   <path></path>
   <restRequestMethod>GET</restRequestMethod>
   <restUrl>https://api.openweathermap.org/data/2.5/forecast?lat=6.2474&amp;lon=106.8061&amp;appid=f57036045bb4cd4bafc64e581d6d1eb8</restUrl>
   <serviceType>RESTful</serviceType>
   <soapBody></soapBody>
   <soapHeader></soapHeader>
   <soapRequestMethod></soapRequestMethod>
   <soapServiceEndpoint></soapServiceEndpoint>
   <soapServiceFunction></soapServiceFunction>
   <socketTimeout>0</socketTimeout>
   <useServiceInfoFromWsdl>true</useServiceInfoFromWsdl>
   <verificationScript>import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import groovy.json.JsonSlurper
import static org.assertj.core.api.Assertions.*

def response = WS.sendRequest(findTestObject('Object Repository/Forecast_JakartaSelatan'))

// Status Code
WS.verifyResponseStatusCode(response, 200)

// JSON parsing
def slurper = new JsonSlurper()
def json = slurper.parseText(response.getResponseText())

// Struktur dan value penting
assertThat(json.city.name).containsIgnoringCase(&quot;Jakarta&quot;)
assertThat(json.list).isNotEmpty()

// JSON Schema sederhana (manual)
json.list.each {
    assertThat(it).containsKey(&quot;dt&quot;)
    assertThat(it.main).containsKey(&quot;temp&quot;)
    assertThat(it.weather[0]).containsKey(&quot;description&quot;)
}
</verificationScript>
   <wsdlAddress></wsdlAddress>
</WebServiceRequestEntity>
